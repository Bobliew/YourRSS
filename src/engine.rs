use crate::{
    catalog::{Catalog, Exclusion},
    ingest::Ingestor,
    model::{Article, NewsPage, NewsQuery, SourceState},
    store::Store,
};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::Arc,
};

#[derive(Clone)]
pub struct Engine(Arc<Inner>);

struct Inner {
    db: Store,
    fetcher: Ingestor,
    lock_path: PathBuf,
    excluded: Vec<Exclusion>,
}

#[derive(Serialize)]
pub struct Sources {
    pub sources: Vec<SourceState>,
    pub excluded: Vec<Exclusion>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub refreshing: bool,
    pub articles: usize,
    pub sources: usize,
    pub healthy: usize,
    pub updated_at: Option<String>,
}

impl Engine {
    /// A catalog supplied once remains active for subsequent CLI and MCP processes.
    pub fn configured(dir: &Path, supplied: Option<&Path>, concurrency: usize) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let setup = File::options()
            .create(true)
            .write(true)
            .read(true)
            .truncate(false)
            .open(dir.join("catalog.lock"))?;
        setup.lock()?;
        let active = dir.join("catalog.json");
        let path = supplied.or_else(|| active.is_file().then_some(active.as_path()));
        let catalog = Catalog::load(path)?;
        let pending = if supplied.is_some() {
            let mut temp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(temp.as_file_mut(), &catalog)?;
            temp.as_file().sync_all()?;
            Some(temp)
        } else {
            None
        };
        let engine = Self::open(dir, catalog, concurrency)?;
        if let Some(temp) = pending {
            temp.persist(active)?;
        }
        Ok(engine)
    }

    pub fn integrations(&self) -> Result<serde_json::Value> {
        let dir = self
            .0
            .lock_path
            .parent()
            .context("missing data directory")?
            .canonicalize()?;
        let exe = std::env::current_exe()?;
        Ok(serde_json::json!({"mcp":{"mcpServers":{"yourrss":{
            "command":exe, "args":["--data-dir",dir,"mcp"]
        }}}}))
    }

    pub fn open(dir: &Path, catalog: Catalog, concurrency: usize) -> Result<Self> {
        fs::create_dir_all(dir)
            .with_context(|| format!("create data directory {}", dir.display()))?;
        let db = Store::open(&dir.join("news.sqlite3"), &catalog.feeds)?;
        Ok(Self(Arc::new(Inner {
            db,
            fetcher: Ingestor::new(concurrency)?,
            lock_path: dir.join("refresh.lock"),
            excluded: catalog.excluded,
        })))
    }

    async fn read<T: Send + 'static>(
        &self,
        f: impl FnOnce(Store) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let db = self.0.db.clone();
        tokio::task::spawn_blocking(move || f(db)).await?
    }

    pub async fn news(&self, query: NewsQuery) -> Result<NewsPage> {
        self.read(move |db| db.news(&query)).await
    }

    pub async fn article(&self, id: String) -> Result<Option<Article>> {
        self.read(move |db| db.article(&id)).await
    }

    pub async fn sources(&self) -> Result<Sources> {
        Ok(Sources {
            sources: self.read(|db| db.sources()).await?,
            excluded: self.0.excluded.clone(),
        })
    }

    pub async fn status(&self) -> Result<Status> {
        let rows = self.read(|db| db.sources()).await?;
        Ok(Status {
            refreshing: self.refreshing()?,
            articles: rows.iter().map(|s| s.count).sum(),
            sources: rows.len(),
            healthy: rows.iter().filter(|s| s.status == "ok").count(),
            updated_at: rows.into_iter().filter_map(|s| s.checked_at).max(),
        })
    }

    fn lock_file(&self) -> Result<File> {
        Ok(File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&self.0.lock_path)?)
    }
    fn refreshing(&self) -> Result<bool> {
        match self.lock_file()?.try_lock_shared() {
            Ok(()) => Ok(false),
            Err(std::fs::TryLockError::WouldBlock) => Ok(true),
            Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }
    fn acquire(&self) -> Result<Option<File>> {
        let lock = self.lock_file()?;
        match lock.try_lock() {
            Ok(()) => Ok(Some(lock)),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(e)) => Err(e.into()),
        }
    }

    async fn run_refresh(&self, _guard: File) -> Result<()> {
        self.0.fetcher.refresh(&self.0.db).await
    }

    pub async fn refresh(&self) -> Result<bool> {
        let Some(guard) = self.acquire()? else {
            return Ok(false);
        };
        self.run_refresh(guard).await?;
        Ok(true)
    }

    pub fn start_refresh(&self) -> Result<bool> {
        let Some(guard) = self.acquire()? else {
            return Ok(false);
        };
        let this = self.clone();
        tokio::spawn(async move {
            if let Err(error) = this.run_refresh(guard).await {
                eprintln!("refresh failed: {error:#}");
            }
        });
        Ok(true)
    }
}
