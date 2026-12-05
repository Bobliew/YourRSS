use crate::model::{
    Article, DEFAULT_PAGE_SIZE, FetchResult, MAX_FEED_ITEMS, NewsPage, NewsQuery, Source,
    SourceState, term,
};
use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Row, Transaction, TransactionBehavior, params,
    params_from_iter, types::Value,
};
use std::{
    collections::HashSet,
    fs,
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const FORMAT_ID: i64 = 0x524C5946; // ASCII RLYF
const SCHEMA_VERSION: i64 = 1;
const ARTICLE_COLS: &str = "a.id,a.source_id,a.title,a.summary,a.url,a.published_at";

const SCHEMA: &str = "
CREATE TABLE sources (
    id TEXT PRIMARY KEY,
    url TEXT NOT NULL,
    category TEXT NOT NULL,
    search_name TEXT NOT NULL,
    definition TEXT NOT NULL,
    position INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    checked_at TEXT,
    last_success TEXT,
    error TEXT,
    etag TEXT,
    last_modified TEXT,
    next_fetch_at TEXT
);
CREATE TABLE articles (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    id TEXT NOT NULL UNIQUE,
    source_id TEXT NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    summary TEXT NOT NULL,
    url TEXT NOT NULL,
    published_at TEXT,
    sort_time INTEGER NOT NULL,
    search_text TEXT NOT NULL
);
CREATE INDEX timeline ON articles(sort_time DESC,seq DESC);
CREATE INDEX source_timeline ON articles(source_id,sort_time DESC,seq DESC);
CREATE INDEX source_category ON sources(category,id);
";

type LockedConnection = Arc<Mutex<Connection>>;

struct Connections {
    writer: LockedConnection,
    readers: Vec<LockedConnection>,
    next_reader: AtomicUsize,
}

/// One serialized writer and a fixed number of read connections share SQLite's WAL.
#[derive(Clone)]
pub struct Store(Arc<Connections>);

fn lock(conn: &LockedConnection) -> Result<MutexGuard<'_, Connection>> {
    conn.lock()
        .map_err(|_| anyhow::anyhow!("database connection lock poisoned"))
}

fn prepare_connection(conn: &Connection) -> Result<()> {
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", true)?;
    conn.set_prepared_statement_cache_capacity(48);
    Ok(())
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let identity: i64 = tx.pragma_query_value(None, "application_id", |r| r.get(0))?;
    if identity == 0 && version == 0 {
        let occupied: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%')", [], |r| r.get(0))?;
        ensure!(!occupied, "database already contains unrelated tables");
        tx.execute_batch(SCHEMA)?;
        tx.pragma_update(None, "application_id", FORMAT_ID)?;
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    } else {
        ensure!(
            identity == FORMAT_ID,
            "database was created by another application"
        );
        ensure!(
            version == SCHEMA_VERSION,
            "unsupported YourRSS database version {version}"
        );
    }
    tx.commit()?;
    Ok(())
}

fn sync_catalog(conn: &mut Connection, catalog: &[Source]) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(
        "CREATE TEMP TABLE IF NOT EXISTS active_ids (id TEXT PRIMARY KEY) WITHOUT ROWID;
                      DELETE FROM active_ids;",
    )?;
    for (position, source) in catalog.iter().enumerate() {
        tx.execute("INSERT INTO active_ids VALUES (?)", [&source.id])
            .with_context(|| format!("duplicate source ID: {}", source.id))?;
        // Changing the endpoint under an existing ID invalidates its validators and cached items.
        tx.execute(
            "DELETE FROM sources WHERE id=? AND url<>?",
            params![source.id, source.url],
        )?;
        tx.execute(
            "INSERT INTO sources(id,url,category,search_name,definition,position) VALUES (?,?,?,?,?,?)
             ON CONFLICT(id) DO UPDATE SET category=excluded.category,search_name=excluded.search_name,
                definition=excluded.definition,position=excluded.position
             WHERE sources.definition<>excluded.definition OR sources.position<>excluded.position",
            params![source.id, source.url, source.category, source.name.to_lowercase(),
                    serde_json::to_string(source)?, position as i64],
        )?;
    }
    tx.execute(
        "DELETE FROM sources WHERE id NOT IN (SELECT id FROM active_ids)",
        [],
    )?;
    tx.commit()?;
    Ok(())
}

impl Store {
    pub fn open(path: &Path, sources: &[Source]) -> Result<Self> {
        let in_memory = path == Path::new(":memory:");
        if !in_memory && let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        let mut writer = Connection::open(path).context("open SQLite database")?;
        prepare_connection(&writer)?;
        // Validate ownership before switching an existing database into WAL mode.
        migrate(&mut writer)?;
        if !in_memory {
            let mode: String = writer.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))?;
            ensure!(mode == "wal", "SQLite WAL journal mode unavailable");
            writer.pragma_update(None, "synchronous", "NORMAL")?;
        }
        sync_catalog(&mut writer, sources)?;
        writer.execute_batch("CREATE TEMP TABLE batch_ids(id TEXT PRIMARY KEY) WITHOUT ROWID")?;
        let writer = Arc::new(Mutex::new(writer));
        let mut readers = Vec::new();
        if in_memory {
            readers.push(Arc::clone(&writer));
        } else {
            for _ in 0..4 {
                let reader = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
                prepare_connection(&reader)?;
                readers.push(Arc::new(Mutex::new(reader)));
            }
        }
        Ok(Self(Arc::new(Connections {
            writer,
            readers,
            next_reader: AtomicUsize::new(0),
        })))
    }

    fn reader(&self) -> Result<MutexGuard<'_, Connection>> {
        let index = self.0.next_reader.fetch_add(1, Ordering::Relaxed) % self.0.readers.len();
        lock(&self.0.readers[index])
    }

    pub fn sources(&self) -> Result<Vec<SourceState>> {
        let conn = self.reader()?;
        let mut stmt = conn.prepare_cached(
            "SELECT s.definition,s.status,(SELECT count(*) FROM articles a WHERE a.source_id=s.id),
                s.checked_at,s.last_success,s.error,s.etag,s.last_modified,s.next_fetch_at
             FROM sources s ORDER BY s.position",
        )?;
        let mut rows = stmt.query([])?;
        let mut states = Vec::new();
        while let Some(row) = rows.next()? {
            states.push(SourceState {
                source: serde_json::from_str(row.get_ref(0)?.as_str()?)?,
                status: row.get(1)?,
                count: row.get(2)?,
                checked_at: row.get(3)?,
                last_success: row.get(4)?,
                error: row.get(5)?,
                etag: row.get(6)?,
                last_modified: row.get(7)?,
                next_fetch_at: row.get(8)?,
            });
        }
        Ok(states)
    }

    pub fn article(&self, id: &str) -> Result<Option<Article>> {
        let conn = self.reader()?;
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT {ARTICLE_COLS} FROM articles a WHERE a.id=?"
        ))?;
        Ok(stmt.query_row([id], article).optional()?)
    }

    pub fn news(&self, query: &NewsQuery) -> Result<NewsPage> {
        let cursor = query.bounds()?;
        let mut conn = self.reader()?;
        let tx = conn.transaction()?;
        let high_water = match &cursor {
            Some(c) => c.high_water,
            None => tx.query_row("SELECT COALESCE(MAX(seq),0) FROM articles", [], |r| {
                r.get(0)
            })?,
        };
        let mut args = vec![Value::Integer(high_water)];
        let mut from = String::from(" FROM articles a");
        if term(&query.category).is_some() || term(&query.q).is_some() {
            from.push_str(" JOIN sources s ON s.id=a.source_id");
        }
        from.push_str(" WHERE a.seq<=?");
        if let Some(source) = term(&query.source) {
            from.push_str(" AND a.source_id=?");
            args.push(Value::Text(source.into()));
        }
        if let Some(category) = term(&query.category) {
            from.push_str(" AND s.category=?");
            args.push(Value::Text(category.into()));
        }
        if let Some(scope) = term(&query.scope) {
            from.push_str(" AND a.source_id IN (SELECT id FROM sources WHERE json_extract(definition,'$.scope')=?)");
            args.push(Value::Text(scope.into()));
        }
        if let Some(text) = term(&query.q) {
            // Literal substring matching supports single Han characters and treats % and _ as text.
            from.push_str(" AND (instr(a.search_text,?)>0 OR instr(s.search_name,?)>0)");
            let needle = Value::Text(text.to_lowercase());
            args.push(needle.clone());
            args.push(needle);
        }
        let total = tx
            .prepare_cached(&format!("SELECT count(*){from}"))?
            .query_row(params_from_iter(&args), |r| r.get(0))?;
        if let Some(c) = cursor {
            from.push_str(" AND (a.sort_time,a.seq)<(?,?)");
            args.push(Value::Integer(c.sort_time));
            args.push(Value::Integer(c.sequence));
        }
        let limit = query.limit.unwrap_or(DEFAULT_PAGE_SIZE);
        args.push(Value::Integer((limit + 1) as i64));
        let sql = format!(
            "SELECT {ARTICLE_COLS},a.sort_time,a.seq{from} ORDER BY a.sort_time DESC,a.seq DESC LIMIT ?"
        );
        let mut stmt = tx.prepare_cached(&sql)?;
        let mut rows = stmt.query(params_from_iter(&args))?;
        let mut items = Vec::with_capacity(limit);
        let mut last_key = None;
        let mut next_cursor = None;
        while let Some(row) = rows.next()? {
            if items.len() == limit {
                next_cursor = last_key.map(|(time, seq)| query.after(high_water, time, seq));
                break;
            }
            items.push(article(row)?);
            last_key = Some((row.get(6)?, row.get(7)?));
        }
        Ok(NewsPage {
            items,
            next_cursor,
            total,
        })
    }

    /// Apply a fetch result as one transaction. Failures preserve all last-good items.
    pub fn save(&self, id: &str, result: &FetchResult) -> Result<()> {
        self.apply(id, None, result)?;
        Ok(())
    }

    /// Discard a response if the source changed or another worker committed since dispatch.
    pub fn save_if_current(&self, original: &SourceState, result: &FetchResult) -> Result<bool> {
        self.apply(&original.source.id, Some(original), result)
    }

    fn apply(
        &self,
        id: &str,
        original: Option<&SourceState>,
        result: &FetchResult,
    ) -> Result<bool> {
        let mut conn = lock(&self.0.writer)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let previous = tx
            .query_row(
                "SELECT url,checked_at,last_success FROM sources WHERE id=?",
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                    ))
                },
            )
            .optional()?;
        let Some((url, checked, success)) = previous else {
            if original.is_some() {
                return Ok(false);
            }
            bail!("unknown source: {id}");
        };
        if original.is_some_and(|s| s.source.url != url || s.checked_at != checked) {
            return Ok(false);
        }
        let now = Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true);
        match result {
            FetchResult::Updated {
                items,
                etag,
                last_modified,
                next_fetch_at,
            } => {
                let count = write_items(&tx, id, items)?;
                tx.execute(
                    "UPDATE sources SET status=?,checked_at=?2,last_success=?2,error=NULL,
                            etag=?3,last_modified=?4,next_fetch_at=?5 WHERE id=?6",
                    params![
                        if count == 0 { "empty" } else { "ok" },
                        now,
                        etag,
                        last_modified,
                        next_fetch_at,
                        id
                    ],
                )?;
            }
            FetchResult::NotModified { next_fetch_at } => {
                ensure!(
                    success.is_some(),
                    "received 304 without a saved snapshot for {id}"
                );
                tx.execute("UPDATE sources SET status=CASE WHEN EXISTS(SELECT 1 FROM articles WHERE source_id=?3) THEN 'ok' ELSE 'empty' END,
                            checked_at=?1,last_success=?1,error=NULL,next_fetch_at=?2 WHERE id=?3", params![now,next_fetch_at,id])?;
            }
            FetchResult::Failed {
                error,
                next_fetch_at,
            } => {
                tx.execute("UPDATE sources SET status='error',checked_at=?,error=?,next_fetch_at=? WHERE id=?", params![now,error,next_fetch_at,id])?;
            }
        }
        tx.commit()?;
        Ok(true)
    }
}

fn article(row: &Row<'_>) -> rusqlite::Result<Article> {
    Ok(Article {
        id: row.get(0)?,
        source_id: row.get(1)?,
        title: row.get(2)?,
        summary: row.get(3)?,
        url: row.get(4)?,
        published_at: row.get(5)?,
    })
}

fn write_items(tx: &Transaction<'_>, source_id: &str, items: &[Article]) -> Result<usize> {
    tx.execute("DELETE FROM batch_ids", [])?;
    let mut keep = tx.prepare_cached("INSERT INTO batch_ids VALUES (?)")?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO articles (id,source_id,title,summary,url,published_at,sort_time,search_text)
         VALUES (?,?,?,?,?,?,?,?)
         ON CONFLICT(id) DO UPDATE SET
             seq=CASE WHEN articles.sort_time<>excluded.sort_time THEN excluded.seq ELSE articles.seq END,
             title=excluded.title,summary=excluded.summary,url=excluded.url,published_at=excluded.published_at,
             sort_time=excluded.sort_time,search_text=excluded.search_text
         WHERE articles.source_id=excluded.source_id AND (articles.title<>excluded.title OR articles.summary<>excluded.summary
               OR articles.url<>excluded.url OR articles.published_at IS NOT excluded.published_at)",
    )?;
    let mut ids = HashSet::new();
    let mut urls = HashSet::new();
    for item in items {
        ensure!(
            item.source_id == source_id && !item.id.is_empty(),
            "article identity does not match source {source_id}"
        );
        if ids.contains(item.id.as_str()) || urls.contains(item.url.as_str()) {
            continue;
        }
        ids.insert(item.id.as_str());
        urls.insert(item.url.as_str());
        let date = item
            .published_at
            .as_deref()
            .map(DateTime::parse_from_rfc3339)
            .transpose()?;
        let timestamp = date.as_ref().map_or(i64::MIN, DateTime::timestamp_micros);
        let normalized = date.map(|t| {
            t.with_timezone(&Utc)
                .to_rfc3339_opts(SecondsFormat::AutoSi, true)
        });
        let search = format!(
            "{}\n{}",
            item.title.to_lowercase(),
            item.summary.to_lowercase()
        );
        keep.execute([&item.id])?;
        insert.execute(params![
            item.id,
            source_id,
            item.title,
            item.summary,
            item.url,
            normalized,
            timestamp,
            search
        ])?;
        if ids.len() == MAX_FEED_ITEMS {
            break;
        }
    }
    tx.execute(
        "DELETE FROM articles WHERE source_id=? AND id NOT IN (SELECT id FROM batch_ids)",
        [source_id],
    )?;
    let count: usize = tx.query_row(
        "SELECT count(*) FROM articles WHERE source_id=?",
        [source_id],
        |r| r.get(0),
    )?;
    ensure!(count == ids.len(), "conflicting article ID across sources");
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::QueryError;

    fn source(id: &str) -> Source {
        Source {
            id: id.into(),
            name: format!("通讯 {id}"),
            url: format!("https://example.org/{id}.xml"),
            category: "科技".into(),
            ..Source::default()
        }
    }

    fn item(source: &str, id: &str, date: Option<&str>) -> Article {
        Article {
            id: id.into(),
            source_id: source.into(),
            title: format!("新闻 {id}"),
            summary: "AbC 99%_".into(),
            url: format!("https://example.org/{source}/{id}"),
            published_at: date.map(str::to_owned),
        }
    }

    fn updated(items: Vec<Article>) -> FetchResult {
        FetchResult::Updated {
            items,
            etag: Some("version".into()),
            last_modified: None,
            next_fetch_at: None,
        }
    }

    #[test]
    fn keyset_pagination_handles_ties_new_backdated_items_and_undated_entries() -> Result<()> {
        let store = Store::open(Path::new(":memory:"), &[source("desk")])?;
        let date = Some("2025-01-01T00:00:00Z");
        let mut original = vec![
            item("desk", "a", date),
            item("desk", "b", date),
            item("desk", "unknown", None),
        ];
        store.save("desk", &updated(original.clone()))?;
        let mut query = NewsQuery {
            limit: Some(1),
            ..NewsQuery::default()
        };
        let first = store.news(&query)?;
        assert_eq!(first.items[0].id, "b");
        query.cursor = first.next_cursor;
        original.push(item("desk", "later", Some("2001-01-01T00:00:00Z")));
        store.save("desk", &updated(original))?;
        let second = store.news(&query)?;
        assert_eq!(second.total, 3);
        assert_eq!(second.items[0].id, "a");
        query.cursor = second.next_cursor;
        let last = store.news(&query)?;
        assert_eq!(last.items[0].id, "unknown");
        assert!(last.next_cursor.is_none());
        assert_eq!(store.news(&NewsQuery::default())?.total, 4);
        query.category = Some("different".into());
        assert!(store.news(&query).unwrap_err().is::<QueryError>());
        assert!(
            store
                .news(&NewsQuery {
                    cursor: Some("!bad".into()),
                    ..NewsQuery::default()
                })
                .unwrap_err()
                .is::<QueryError>()
        );
        Ok(())
    }

    #[test]
    fn searches_chinese_titles_literal_wildcards_and_source_names() -> Result<()> {
        let direct = Source {
            scope: "直接来源".into(),
            ..source("desk")
        };
        let extra = Source {
            scope: "延伸订阅".into(),
            ..source("wire")
        };
        let store = Store::open(Path::new(":memory:"), &[direct, extra])?;
        store.save("desk", &updated(vec![item("desk", "a", None)]))?;
        store.save("wire", &updated(vec![item("wire", "b", None)]))?;
        for needle in ["新", "abc", "99%_", "通讯"] {
            let query = NewsQuery {
                q: Some(needle.into()),
                scope: Some("直接来源".into()),
                category: Some("科技".into()),
                ..NewsQuery::default()
            };
            let page = store.news(&query)?;
            assert_eq!(page.total, 1);
            assert_eq!(page.items[0].id, "a");
        }
        Ok(())
    }

    #[test]
    fn refresh_is_atomic_and_retains_the_previous_success_after_errors() -> Result<()> {
        let store = Store::open(Path::new(":memory:"), &[source("desk")])?;
        let initial = store.sources()?.remove(0);
        let a = item("desk", "a", Some("2025-01-01T09:00:00+08:00"));
        assert!(store.save_if_current(&initial, &updated(vec![a.clone(), a.clone()]))?);
        assert!(!store.save_if_current(&initial, &updated(vec![]))?);
        let before = store.sources()?.remove(0);
        store.save(
            "desk",
            &FetchResult::Failed {
                error: "timeout".into(),
                next_fetch_at: None,
            },
        )?;
        let failed = store.sources()?.remove(0);
        assert_eq!(failed.status, "error");
        assert_eq!(failed.count, 1);
        assert_eq!(failed.etag, before.etag);
        assert_eq!(failed.last_success, before.last_success);
        store.save(
            "desk",
            &FetchResult::NotModified {
                next_fetch_at: None,
            },
        )?;
        assert_eq!(store.sources()?[0].status, "ok");
        assert!(
            store
                .save(
                    "desk",
                    &updated(vec![
                        item("desk", "b", None),
                        item("desk", "bad", Some("bad date"))
                    ])
                )
                .is_err()
        );
        assert!(store.article("b")?.is_none());
        assert_eq!(
            store.article("a")?.unwrap().published_at.as_deref(),
            Some("2025-01-01T01:00:00Z")
        );
        store.save("desk", &updated(vec![]))?;
        assert_eq!(store.sources()?[0].status, "empty");
        assert!(store.article("a")?.is_none());
        Ok(())
    }

    #[test]
    fn file_database_reopens_across_clients_and_invalidates_changed_endpoints() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("state").join("items.sqlite3");
        let config = [source("desk"), source("wire")];
        let writer = Store::open(&path, &config)?;
        let original = writer.sources()?.remove(0);
        writer.save("desk", &updated(vec![item("desk", "id", None)]))?;
        let reader = Store::open(&path, &config)?;
        assert_eq!(reader.news(&NewsQuery::default())?.total, 1);
        let mut different = source("desk");
        different.url.push_str("?new=1");
        let changed = Store::open(&path, &[different])?;
        assert_eq!(changed.news(&NewsQuery::default())?.total, 0);
        assert_eq!(writer.sources()?.len(), 1);
        assert!(changed.sources()?[0].etag.is_none());
        assert!(!writer.save_if_current(&original, &updated(vec![]))?);
        Ok(())
    }

    #[test]
    fn snapshots_are_bounded_and_id_collisions_cannot_replace_another_source() -> Result<()> {
        let store = Store::open(Path::new(":memory:"), &[source("desk"), source("other")])?;
        let items = (0..100)
            .map(|n| item("desk", &n.to_string(), None))
            .collect();
        store.save("desk", &updated(items))?;
        assert_eq!(store.news(&NewsQuery::default())?.total, MAX_FEED_ITEMS);
        assert!(store.article("99")?.is_none());
        assert!(
            store
                .save("other", &updated(vec![item("other", "0", None)]))
                .is_err()
        );
        assert_eq!(store.article("0")?.unwrap().source_id, "desk");
        assert_eq!(store.sources()?[1].status, "pending");
        Ok(())
    }

    /// Measure a realistic bounded cache using a real temporary database and warmed connections.
    #[test]
    #[ignore = "local performance measurement; use --release --ignored --nocapture"]
    fn query_benchmark() -> Result<()> {
        use std::{hint::black_box, time::Instant};
        let dir = tempfile::tempdir()?;
        let sources: Vec<_> = (0..65).map(|n| source(&format!("source-{n:02}"))).collect();
        let store = Store::open(&dir.path().join("benchmark.sqlite3"), &sources)?;
        let load = Instant::now();
        for (n, feed) in sources.iter().enumerate() {
            let mut articles = Vec::new();
            for i in 0..MAX_FEED_ITEMS {
                let mut article = item(
                    &feed.id,
                    &format!("{}-{i:03}", feed.id),
                    Some("2026-01-08T12:00:00Z"),
                );
                article.title = if i % 11 == 0 {
                    format!("芯片公司季度公告 {n}/{i}")
                } else {
                    format!("Publisher release {n}/{i}")
                };
                article.summary = "Markets, technology and international coverage. ".repeat(5);
                articles.push(article);
            }
            store.save(&feed.id, &updated(articles))?;
        }
        eprintln!("Fixture: 65 feeds × 80 items; writes: {:?}", load.elapsed());
        for (label, query) in [
            ("timeline", NewsQuery::default()),
            (
                "source",
                NewsQuery {
                    source: Some("source-12".into()),
                    ..NewsQuery::default()
                },
            ),
            (
                "CJK substring",
                NewsQuery {
                    q: Some("芯片".into()),
                    ..NewsQuery::default()
                },
            ),
        ] {
            for _ in 0..8 {
                black_box(store.news(&query)?);
            }
            let mut times = Vec::new();
            for _ in 0..200 {
                let start = Instant::now();
                black_box(store.news(&query)?);
                times.push(start.elapsed());
            }
            times.sort();
            eprintln!(
                "{label}: median={:?}; p95={:?} (200 warmed pages, 30 items)",
                times[99], times[189]
            );
        }
        Ok(())
    }
}
