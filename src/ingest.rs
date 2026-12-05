//! Bounded, conditional retrieval of publisher feeds.
use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result, anyhow, ensure};
use chrono::{DateTime, SecondsFormat, Utc};
use feed_rs::parser;
use futures_util::{StreamExt, stream};
use reqwest::{
    Client, Response, StatusCode, Url,
    header::{self, HeaderMap, HeaderName},
    redirect::Policy,
};
use scraper::{Html, Node};
use sha2::{Digest, Sha256};
use tokio::task;

use crate::model::{Article, FetchResult, MAX_FEED_ITEMS, SourceState};
use crate::store::Store;

const MAX_BODY_BYTES: usize = 12 * 1024 * 1024;
const MIN_REFRESH: Duration = Duration::from_secs(60);
const ERROR_BACKOFF: Duration = Duration::from_secs(120);

pub struct Ingestor {
    client: Client,
    concurrency: usize,
}

impl Ingestor {
    pub fn new(concurrency: usize) -> Result<Self> {
        ensure!(
            (1..=32).contains(&concurrency),
            "concurrency must be in 1..=32"
        );
        let client = Client::builder()
            .user_agent(concat!(
                "YourRSS/",
                env!("CARGO_PKG_VERSION"),
                " (RSS reader)"
            ))
            .connect_timeout(Duration::from_secs(7))
            .timeout(Duration::from_secs(25))
            .pool_max_idle_per_host(2)
            .redirect(Policy::custom(|attempt| {
                if attempt.previous().len() > 6 || !web_url(attempt.url()) {
                    attempt.error("unsupported redirect or too many redirects")
                } else {
                    attempt.follow()
                }
            }))
            .build()?;
        Ok(Self {
            client,
            concurrency,
        })
    }

    /// Fetch due sources. Independent feeds continue even if a database write fails.
    pub async fn refresh(&self, store: &Store) -> Result<()> {
        let db = store.clone();
        let sources = task::spawn_blocking(move || db.sources()).await??;
        let now = Utc::now();
        let due = sources.into_iter().filter(|s| {
            s.next_fetch_at
                .as_deref()
                .and_then(|d| DateTime::parse_from_rfc3339(d).ok())
                .is_none_or(|time| time <= now)
        });
        let mut jobs = stream::iter(due)
            .map(|source| {
                let db = store.clone();
                async move {
                    let result = self.fetch(&source).await;
                    task::spawn_blocking(move || db.save_if_current(&source, &result))
                        .await
                        .context("feed storage task stopped")?
                        .map(|_| ())
                }
            })
            .buffer_unordered(self.concurrency);
        let mut storage_error = None;
        while let Some(result) = jobs.next().await {
            if let Err(error) = result {
                storage_error.get_or_insert(error);
            }
        }
        storage_error.map_or(Ok(()), Err)
    }

    async fn fetch(&self, source: &SourceState) -> FetchResult {
        let due = deadline(SystemTime::now(), ERROR_BACKOFF);
        let failed = |error: String| FetchResult::Failed {
            error,
            next_fetch_at: Some(due.clone()),
        };
        let Ok(url) = Url::parse(&source.source.url) else {
            return failed("invalid feed URL".into());
        };
        if !web_url(&url) {
            return failed("unsupported feed URL".into());
        }
        let mut request = self.client.get(url).header(
            header::ACCEPT,
            "application/rss+xml, application/atom+xml, application/xml, text/xml, */*;q=0.5",
        );
        for (name, value) in [
            (header::IF_NONE_MATCH, source.etag.as_deref()),
            (header::IF_MODIFIED_SINCE, source.last_modified.as_deref()),
        ] {
            if let Some(value) = value.and_then(|s| header::HeaderValue::from_str(s).ok()) {
                request = request.header(name, value);
            }
        }
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                return failed(format!(
                    "request failed: {error}",
                    error = error.without_url()
                ));
            }
        };
        let status = response.status();
        let backoff = if status.is_success() || status == StatusCode::NOT_MODIFIED {
            MIN_REFRESH
        } else {
            ERROR_BACKOFF
        };
        let next_fetch_at = Some(next_fetch(response.headers(), SystemTime::now(), backoff));
        if status == StatusCode::NOT_MODIFIED && source.last_success.is_some() {
            return FetchResult::NotModified { next_fetch_at };
        }
        if status != StatusCode::OK {
            return FetchResult::Failed {
                error: format!("HTTP {status}"),
                next_fetch_at,
            };
        }
        let etag = header_value(response.headers(), header::ETAG).map(str::to_owned);
        let last_modified =
            header_value(response.headers(), header::LAST_MODIFIED).map(str::to_owned);
        let base = response.url().clone();
        let id = source.source.id.clone();
        let parsed: Result<Vec<Article>> = async {
            let body = read_body(response).await?;
            task::spawn_blocking(move || parse(&body, &id, &base))
                .await
                .context("feed parser task stopped")?
        }
        .await;
        match parsed {
            Ok(items) => FetchResult::Updated {
                items,
                etag,
                last_modified,
                next_fetch_at,
            },
            Err(error) => FetchResult::Failed {
                error: error.to_string(),
                next_fetch_at,
            },
        }
    }
}

fn header_value(headers: &HeaderMap, name: HeaderName) -> Option<&str> {
    headers.get(name)?.to_str().ok()
}

fn deadline(now: SystemTime, delay: Duration) -> String {
    // Bound untrusted numeric dates to the range supported by common API clients.
    let delay = delay.min(Duration::from_secs(100 * 366 * 86400));
    DateTime::<Utc>::from(now + delay).to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn next_fetch(headers: &HeaderMap, now: SystemTime, minimum: Duration) -> String {
    let age = header_value(headers, header::AGE)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let max_age = headers
        .get_all(header::CACHE_CONTROL)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|s| s.split(','))
        .filter_map(|s| s.trim().split_once('='))
        .find_map(|(key, val)| {
            key.trim()
                .eq_ignore_ascii_case("max-age")
                .then(|| val.trim().trim_matches('"').parse::<u64>().ok())
                .flatten()
        });
    let expires =
        header_value(headers, header::EXPIRES).and_then(|s| httpdate::parse_http_date(s).ok());
    let cache_wait = match max_age {
        Some(secs) => Duration::from_secs(secs.saturating_sub(age)),
        None => expires
            .and_then(|t| t.duration_since(now).ok())
            .unwrap_or_default(),
    };
    let retry = header_value(headers, header::RETRY_AFTER)
        .and_then(|s| {
            s.parse()
                .ok()
                .map(Duration::from_secs)
                .or_else(|| httpdate::parse_http_date(s).ok()?.duration_since(now).ok())
        })
        .unwrap_or_default();
    deadline(now, minimum.max(retry).max(cache_wait))
}

async fn read_body(mut response: Response) -> Result<Vec<u8>> {
    ensure!(
        response.content_length().unwrap_or(0) <= MAX_BODY_BYTES as u64,
        "feed exceeds 12 MiB"
    );
    let mut body =
        Vec::with_capacity(response.content_length().unwrap_or(16384).min(262144) as usize);
    while let Some(chunk) = response.chunk().await.map_err(|e| e.without_url())? {
        ensure!(
            chunk.len() <= MAX_BODY_BYTES - body.len(),
            "feed exceeds 12 MiB"
        );
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn web_url(url: &Url) -> bool {
    matches!(url.scheme(), "https" | "http")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
}

/// Consume only the first visible characters, without splitting UTF-8 or leaving HTML markup.
fn plain(raw: &str, max_chars: usize) -> String {
    fn compact<'a>(parts: impl Iterator<Item = &'a str>, limit: usize) -> String {
        let mut result = String::new();
        let mut used = 0;
        let mut space = false;
        for part in parts {
            for ch in part.chars() {
                if ch.is_whitespace() {
                    space = true;
                    continue;
                }
                if used >= limit || (space && used != 0 && used + 1 >= limit) {
                    result.push('…');
                    return result;
                }
                if space && used != 0 {
                    result.push(' ');
                    used += 1;
                }
                result.push(ch);
                used += 1;
                space = false;
            }
            space = true;
        }
        result
    }
    if !raw.contains(['<', '&']) {
        return compact(std::iter::once(raw), max_chars);
    }
    let doc = Html::parse_fragment(raw);
    let text = doc.root_element().descendants().filter_map(|node| {
        let Node::Text(content) = node.value() else { return None };
        let hidden = node.ancestors().any(|p| matches!(p.value(), Node::Element(el) if matches!(el.name(), "script" | "style" | "template" | "noscript")));
        (!hidden).then_some(content.text.as_ref())
    });
    compact(text, max_chars)
}

fn parse(raw: &[u8], source_id: &str, base: &Url) -> Result<Vec<Article>> {
    let raw = raw.trim_ascii_start();
    let raw = raw
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(raw)
        .trim_ascii_start();
    let feed = parser::Builder::new()
        .base_uri(Some(base.as_str()))
        .build()
        .parse(raw)
        .map_err(|e| anyhow!("invalid feed: {e}"))?;
    let mut seen = HashSet::new();
    let input_entries = feed.entries.len();
    let mut items = Vec::with_capacity(input_entries.min(MAX_FEED_ITEMS));
    for entry in feed.entries {
        let url = entry
            .links
            .iter()
            .filter(|l| matches!(l.rel.as_deref(), None | Some("alternate")))
            .filter_map(|l| base.join(&l.href).ok())
            .find(web_url)
            .or_else(|| Url::parse(&entry.id).ok().filter(web_url));
        let Some(url) = url else { continue };
        let Some(raw_title) = &entry.title else {
            continue;
        };
        let title = plain(&raw_title.content, 512);
        if title.is_empty() || !seen.insert(url.clone()) {
            continue;
        }
        let summary = entry
            .summary
            .as_ref()
            .map(|t| t.content.as_str())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| entry.content.as_ref()?.body.as_deref())
            .map(|s| plain(s, 360))
            .unwrap_or_default();
        let id = Sha256::digest(format!("{source_id}\n{url}").as_bytes());
        let summary = if summary == title {
            String::new()
        } else {
            summary
        };
        items.push(Article {
            id: format!("{id:x}")[..24].into(),
            source_id: source_id.into(),
            title,
            summary,
            url: url.into(),
            published_at: entry
                .published
                .or(entry.updated)
                .map(|d| d.to_rfc3339_opts(SecondsFormat::Secs, true)),
        });
        if items.len() == MAX_FEED_ITEMS {
            break;
        }
    }
    ensure!(
        input_entries == 0 || !items.is_empty(),
        "feed entries have no usable article titles and links"
    );
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, routing::get};

    fn parse_fixture(bytes: &[u8]) -> Vec<Article> {
        parse(
            bytes,
            "fixture",
            &Url::parse("https://feeds.example/feed").unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn rss2_strips_markup_and_deduplicates_safe_links() {
        let bytes = include_bytes!("../tests/fixtures/rss2.xml");
        let stories = parse_fixture(bytes);
        assert_eq!(stories.len(), 2);
        assert_eq!(stories[0].title, "市场 & energy");
        assert_eq!(stories[0].summary, "市场 & energy 新闻");
        assert_eq!(
            stories[0].published_at.as_deref(),
            Some("2026-12-04T07:01:22Z")
        );
        assert_eq!(stories[1].published_at, None);
        assert_eq!(stories[1].url, "https://desk.example/reports/2");
        assert_eq!(stories[0].id, parse_fixture(bytes)[0].id);
    }

    #[test]
    fn rdf_dates_and_undated_items_survive() {
        let stories = parse_fixture(include_bytes!("../tests/fixtures/rss1.xml"));
        assert_eq!(stories.len(), 2);
        assert_eq!(
            stories[0].published_at.as_deref(),
            Some("2026-12-04T08:30:00Z")
        );
        assert_eq!(stories[1].published_at, None);
    }

    #[test]
    fn atom_resolves_alternate_links_and_prefers_published_over_updated() {
        let mut bytes = b" \n\xef\xbb\xbf\n".to_vec();
        bytes.extend_from_slice(include_bytes!("../tests/fixtures/atom.xml"));
        let stories = parse_fixture(&bytes);
        assert_eq!(stories.len(), 1);
        assert_eq!(stories[0].url, "https://desk.example/research/paper");
        assert_eq!(stories[0].summary, "Read & compare.");
        assert_eq!(
            stories[0].published_at.as_deref(),
            Some("2026-12-03T07:10:00Z")
        );
    }

    #[test]
    fn cache_age_and_retry_policy_respect_publisher_timing() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1000);
        let mut headers = HeaderMap::new();
        headers.insert(
            header::CACHE_CONTROL,
            "public, MAX-AGE = \"300\"".parse().unwrap(),
        );
        headers.insert(header::AGE, "40".parse().unwrap());
        assert_eq!(
            next_fetch(&headers, now, MIN_REFRESH),
            deadline(now, Duration::from_secs(260))
        );
        headers.insert(
            header::RETRY_AFTER,
            httpdate::fmt_http_date(now + Duration::from_secs(600))
                .parse()
                .unwrap(),
        );
        assert_eq!(
            next_fetch(&headers, now, MIN_REFRESH),
            deadline(now, Duration::from_secs(600))
        );
    }

    #[test]
    fn truncates_at_character_boundaries_and_rejects_non_web_links() {
        assert_eq!(plain("  中文测试   ABC", 4), "中文测试…");
        assert_eq!(plain("正文 < 3 / €", 50), "正文 < 3 / €");
        assert!(!web_url(
            &Url::parse("https://user:pwd@desk.example/").unwrap()
        ));
        assert!(!web_url(&Url::parse("file:///tmp/a").unwrap()));
    }

    #[test]
    fn an_unusable_feed_does_not_replace_a_good_snapshot_with_an_empty_one() {
        let rss = br#"<rss version="2.0"><channel><title>Desk</title><link>https://desk.example/</link><description>Test</description><item><title>Unavailable</title><link>javascript:void(0)</link></item></channel></rss>"#;
        assert!(
            parse(
                rss,
                "desk",
                &Url::parse("https://desk.example/rss").unwrap()
            )
            .is_err()
        );
    }

    #[tokio::test]
    async fn conditional_get_and_publisher_retry_window() {
        const MODIFIED: &str = "Tue, 01 Dec 2026 10:00:00 GMT";
        let app = Router::new().route(
            "/",
            get(|headers: HeaderMap| async move {
                if header_value(&headers, header::IF_NONE_MATCH) == Some("\"v1\"")
                    && header_value(&headers, header::IF_MODIFIED_SINCE) == Some(MODIFIED)
                {
                    (
                        StatusCode::NOT_MODIFIED,
                        [(header::CACHE_CONTROL, "max-age=600")],
                    )
                } else {
                    (
                        StatusCode::TOO_MANY_REQUESTS,
                        [(header::RETRY_AFTER, "7200")],
                    )
                }
            }),
        );
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/", socket.local_addr().unwrap());
        let server = tokio::spawn(async { axum::serve(socket, app).await.unwrap() });
        let fetcher = Ingestor {
            client: Client::builder().no_proxy().build().unwrap(),
            concurrency: 1,
        };
        let mut source: SourceState = serde_json::from_value(serde_json::json!({
            "id":"test","name":"Fixture","category":"test","url":url,"status":"pending","count":0
        }))
        .unwrap();
        match fetcher.fetch(&source).await {
            FetchResult::Failed {
                error,
                next_fetch_at: Some(next),
            } => {
                assert!(error.contains("429"));
                assert!(
                    DateTime::parse_from_rfc3339(&next).unwrap()
                        > Utc::now() + chrono::Duration::minutes(119)
                );
            }
            other => panic!("expected publisher backoff, got {other:?}"),
        }
        source.last_success = Some("2026-12-01T10:00:00Z".into());
        source.etag = Some("\"v1\"".into());
        source.last_modified = Some(MODIFIED.into());
        assert!(matches!(
            fetcher.fetch(&source).await,
            FetchResult::NotModified { .. }
        ));
        server.abort();
    }

    #[test]
    #[ignore = "local parser throughput measurement; run with --release --ignored --nocapture"]
    fn measure_parser_throughput() {
        use std::fmt::Write as _;
        use std::hint::black_box;
        use std::time::Instant;
        let mut xml = String::from(
            "<rss version=\"2.0\"><channel><title>Bench</title><link>https://desk.example</link><description>Bench</description>",
        );
        for i in 0..MAX_FEED_ITEMS {
            write!(xml,"<item><title>Report {i}</title><link>https://desk.example/{i}</link><description><![CDATA[<p>市场简报。This is a <b>formatted</b> excerpt.</p>]]></description><pubDate>Fri, 04 Dec 2026 15:01:22 +0800</pubDate></item>").unwrap();
        }
        xml.push_str("</channel></rss>");
        let iterations = 200;
        assert_eq!(parse_fixture(xml.as_bytes()).len(), MAX_FEED_ITEMS);
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(parse_fixture(black_box(xml.as_bytes())));
        }
        let elapsed = start.elapsed();
        eprintln!(
            "RSS2 (formatted descriptions and dates): {} entries in {:.3}s ({:.0} entries/s); no network or SQLite",
            iterations * MAX_FEED_ITEMS,
            elapsed.as_secs_f64(),
            (iterations * MAX_FEED_ITEMS) as f64 / elapsed.as_secs_f64()
        );
    }
}
