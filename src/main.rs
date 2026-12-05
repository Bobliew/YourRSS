mod http;
mod mcp;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use directories::ProjectDirs;
use serde::Serialize;
use serde_json::json;
use std::{
    io::{self, Write},
    path::PathBuf,
};
use yourrss::{engine::Engine, model::NewsQuery};

#[derive(Parser)]
#[command(
    name = "yourrss",
    version,
    about = "A local RSS newsroom for people and agents"
)]
struct Cli {
    /// Local database directory shared by the web reader, CLI and MCP clients.
    #[arg(long, global = true, env = "YOURRSS_DATA_DIR")]
    data_dir: Option<PathBuf>,
    /// Replace the bundled public feeds with a local JSON catalog.
    #[arg(long, global = true, env = "YOURRSS_CATALOG")]
    catalog: Option<PathBuf>,
    /// Maximum number of simultaneous publisher requests (1–32).
    #[arg(long,global=true,default_value_t=8,value_parser=clap::value_parser!(u16).range(1..=32))]
    concurrency: u16,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start the loopback web reader and versioned HTTP API.
    Serve {
        #[arg(long, default_value_t = 8877)]
        port: u16,
        /// Poll interval in seconds. Zero disables scheduled polling after startup.
        #[arg(long, default_value_t = 900)]
        poll_seconds: u64,
    },
    /// Start a Model Context Protocol server on stdin/stdout.
    Mcp,
    /// Refresh configured feeds now and print a JSON health summary.
    Refresh,
    /// Search a page of cached articles. Reuse filters with the returned nextCursor.
    News {
        #[arg(long)]
        q: Option<String>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        scope: Option<String>,
        #[arg(long)]
        cursor: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
        /// Emit one JSON object per line, without the page envelope.
        #[arg(long)]
        jsonl: bool,
    },
    /// Read a single article by ID.
    Article { id: String },
    /// Print the source catalog, health and rights metadata.
    Sources,
    /// Print cache and refresh status.
    Status,
}

fn print<T: Serialize>(v: &T) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, v)?;
    writeln!(out)?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let dir = match cli.data_dir {
        Some(path) => path,
        None => ProjectDirs::from("org", "YourRSS", "YourRSS")
            .context("cannot find application data directory; pass --data-dir")?
            .data_local_dir()
            .to_path_buf(),
    };
    let app = Engine::configured(&dir, cli.catalog.as_deref(), cli.concurrency.into())?;
    match cli.command.unwrap_or(Command::Serve {
        port: 8877,
        poll_seconds: 900,
    }) {
        Command::Serve { port, poll_seconds } => http::serve(app, port, poll_seconds).await,
        Command::Mcp => mcp::run(app).await,
        Command::Status => print(&app.status().await?),
        Command::Sources => print(&app.sources().await?),
        Command::Article { id } => print(&app.article(id).await?.context("article not found")?),
        Command::Refresh => {
            let started = app.refresh().await?;
            print(&json!({"started":started,"status":app.status().await?}))
        }
        Command::News {
            q,
            source,
            category,
            scope,
            cursor,
            limit,
            jsonl,
        } => {
            let page = app
                .news(NewsQuery {
                    q,
                    source,
                    category,
                    scope,
                    cursor,
                    limit,
                })
                .await?;
            if jsonl {
                for item in page.items {
                    print(&item)?;
                }
                Ok(())
            } else {
                print(&page)
            }
        }
    }
}
