use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{error::Error, fmt};

pub const MAX_FEED_ITEMS: usize = 80;
pub const DEFAULT_PAGE_SIZE: usize = 30;
pub const MAX_PAGE_SIZE: usize = 100;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub id: String,
    pub name: String,
    pub category: String,
    pub url: String,
    #[serde(default)]
    pub site: String,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub access_price: String,
    #[serde(default)]
    pub reuse: String,
    pub terms_url: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceState {
    #[serde(flatten)]
    pub source: Source,
    pub status: String,
    pub count: usize,
    pub checked_at: Option<String>,
    pub last_success: Option<String>,
    pub error: Option<String>,
    #[serde(skip)]
    pub etag: Option<String>,
    #[serde(skip)]
    pub last_modified: Option<String>,
    pub next_fetch_at: Option<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub id: String,
    pub source_id: String,
    pub title: String,
    pub summary: String,
    pub url: String,
    pub published_at: Option<String>,
}

#[derive(Clone, Debug)]
pub enum FetchResult {
    Updated {
        items: Vec<Article>,
        etag: Option<String>,
        last_modified: Option<String>,
        next_fetch_at: Option<String>,
    },
    NotModified {
        next_fetch_at: Option<String>,
    },
    Failed {
        error: String,
        next_fetch_at: Option<String>,
    },
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewsQuery {
    /// Literal, case-insensitive substring in the title, summary or source name. Supports CJK.
    pub q: Option<String>,
    /// Exact source ID, as returned by the source directory.
    pub source: Option<String>,
    /// Exact category label, as returned by the source directory.
    pub category: Option<String>,
    /// Exact source relationship label, as returned in the source directory's scope field.
    pub scope: Option<String>,
    /// Opaque nextCursor from the preceding response. Reuse the same filters.
    pub cursor: Option<String>,
    /// Page size from 1 to 100, default 30.
    #[schemars(range(min = 1, max = 100))]
    pub limit: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsPage {
    pub items: Vec<Article>,
    pub next_cursor: Option<String>,
    pub total: usize,
}

#[derive(Debug)]
pub struct QueryError(pub &'static str);

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl Error for QueryError {}

pub(crate) fn term(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Cursor {
    version: u8,
    filter: String,
    pub high_water: i64,
    pub sort_time: i64,
    pub sequence: i64,
}

impl NewsQuery {
    pub fn validate(&self) -> Result<(), QueryError> {
        self.bounds().map(|_| ())
    }

    pub(crate) fn bounds(&self) -> Result<Option<Cursor>, QueryError> {
        if !(1..=MAX_PAGE_SIZE).contains(&self.limit.unwrap_or(DEFAULT_PAGE_SIZE)) {
            return Err(QueryError("limit must be between 1 and 100"));
        }
        for value in [&self.q, &self.source, &self.category, &self.scope]
            .into_iter()
            .flatten()
        {
            if value.len() > 512 || value.contains('\0') {
                return Err(QueryError(
                    "filters must contain at most 512 UTF-8 bytes and no NUL",
                ));
            }
        }
        let Some(value) = &self.cursor else {
            return Ok(None);
        };
        let invalid = || QueryError("invalid cursor for these filters");
        if value.len() > 384 {
            return Err(invalid());
        }
        let decoded = URL_SAFE_NO_PAD.decode(value).map_err(|_| invalid())?;
        let cursor: Cursor = serde_json::from_slice(&decoded).map_err(|_| invalid())?;
        if cursor.version != 1
            || cursor.sequence <= 0
            || cursor.sequence > cursor.high_water
            || cursor.filter != self.filter_key()
        {
            return Err(invalid());
        }
        Ok(Some(cursor))
    }

    fn filter_key(&self) -> String {
        let mut hash = Sha256::new();
        for s in [
            term(&self.q).map(str::to_lowercase),
            term(&self.source).map(str::to_owned),
            term(&self.category).map(str::to_owned),
            term(&self.scope).map(str::to_owned),
        ] {
            hash.update(s.as_deref().unwrap_or_default().as_bytes());
            hash.update([0]);
        }
        URL_SAFE_NO_PAD.encode(&hash.finalize()[..12])
    }

    pub(crate) fn after(&self, high_water: i64, sort_time: i64, sequence: i64) -> String {
        let cursor = Cursor {
            version: 1,
            filter: self.filter_key(),
            high_water,
            sort_time,
            sequence,
        };
        URL_SAFE_NO_PAD
            .encode(serde_json::to_vec(&cursor).expect("cursor contains only JSON primitives"))
    }
}
