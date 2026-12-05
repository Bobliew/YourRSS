use crate::model::Source;
use anyhow::{Context, Result, ensure};
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, path::Path};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Exclusion {
    pub name: String,
    pub reason: String,
}

#[derive(Deserialize, Serialize)]
pub struct Catalog {
    pub feeds: Vec<Source>,
    #[serde(default)]
    pub excluded: Vec<Exclusion>,
}

impl Catalog {
    pub fn load(path: Option<&Path>) -> Result<Self> {
        let catalog = if let Some(file) = path {
            serde_json::from_slice(
                &fs::read(file).with_context(|| format!("read catalog {}", file.display()))?,
            )?
        } else {
            let mut first: Self = serde_json::from_str(include_str!("../catalog/primary.json"))?;
            let second: Self = serde_json::from_str(include_str!("../catalog/extended.json"))?;
            first.feeds.extend(second.feeds);
            first.excluded.extend(second.excluded);
            first
        };
        let mut ids = HashSet::new();
        let mut urls = HashSet::new();
        for feed in &catalog.feeds {
            ensure!(
                !feed.id.is_empty()
                    && feed.id.len() <= 128
                    && feed
                        .id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
                "invalid source ID: {}",
                feed.id
            );
            ensure!(!feed.name.trim().is_empty(), "missing name for {}", feed.id);
            ensure!(ids.insert(&feed.id), "duplicate source ID: {}", feed.id);
            let url = Url::parse(&feed.url)
                .with_context(|| format!("invalid feed URL for {}", feed.id))?;
            ensure!(
                matches!(url.scheme(), "http" | "https")
                    && url.host().is_some()
                    && url.username().is_empty()
                    && url.password().is_none(),
                "expected an HTTP(S) URL without credentials for {}",
                feed.id
            );
            ensure!(urls.insert(url), "duplicate feed URL for {}", feed.id);
        }
        Ok(catalog)
    }
}
