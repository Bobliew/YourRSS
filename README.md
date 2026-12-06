# YourRSS

Read RSS and Atom feeds in a browser, search them from the terminal, or ask an AI agent to find stories and cite the original links. The dashboard, CLI, JSON API and MCP server ship in one Rust executable and share a local SQLite cache.

[![Rust CI](https://github.com/Bobliew/YourRSS/actions/workflows/ci.yml/badge.svg)](https://github.com/Bobliew/YourRSS/actions/workflows/ci.yml) · [Rust 1.93+](Cargo.toml) · [MIT license](LICENSE)

**English** · [简体中文](README.zh-CN.md)

[Quick start](#quick-start) · [CLI and HTTP](#cli-and-http) · [Connect an agent](#connect-an-agent) · [Configure feeds](#configure-feeds)

![YourRSS inbox showing the topic filters, source list and stories from sample feeds](docs/screenshots/inbox-demo.png)

*The English dashboard preview with sample feed data. The dashboard on `main` uses Chinese labels. [Preview revision](https://github.com/Bobliew/YourRSS/tree/df1f165e8aafae4bef8c9164453f81fc1a698621)*

[Mobile inbox](docs/screenshots/mobile.png) · [Source directory](docs/screenshots/sources.png) · [Agent setup](docs/screenshots/agents.png)

## Quick start

With Rust 1.93 or newer installed, run these commands from the repository root.

```sh
cargo install --path . --locked
yourrss serve
```

Open the [local dashboard](http://127.0.0.1:8877/). On first launch, YourRSS fetches the 65 bundled feeds. Stories appear as each feed finishes, and later visits open the existing cache.

- In the **News inbox (新闻流)**, choose a topic or publisher, or search titles, summaries and source names. Stories keep their original language.
- In **Sources (订阅源)**, inspect the most recent fetch for each feed, its article count, and the publisher’s access and reuse terms.
- In **Agent setup (Agent 接入)**, copy the MCP configuration for the running reader. It includes the executable path and the data directory that holds your articles.

<details>
<summary>Run from source or launch from Finder</summary>

To run directly from a checkout, use `cargo run --release --locked -- serve`. On macOS you can also run `cargo build --release --locked` once and double-click the launcher in Finder. Keep its terminal window open while reading. [macOS launcher](scripts/start-mac.command)

</details>

## CLI and HTTP

For the latest five cached stories, run `yourrss news --limit 5` in a second terminal. To narrow the results or process them in a pipeline, use the CLI filters and JSON Lines output.

```sh
yourrss news --q "芯片" --limit 5
yourrss news --source techflow --limit 20 --jsonl
yourrss sources
yourrss status
```

The CLI can also run on its own. Call `yourrss refresh` to fetch due feeds. CLI data goes to stdout and diagnostics go to stderr.

With the dashboard running, the same stories are available over HTTP. This example searches for “芯片” (chips) and returns up to five matches.

```sh
curl -G http://127.0.0.1:8877/api/v1/articles --data-urlencode 'q=芯片' --data 'limit=5'
```

The response contains `items`, `total` and `nextCursor`. To get another page, keep the filters and pass `nextCursor` as `cursor`. Each item includes the publisher’s URL and source ID. A null `publishedAt` means the feed supplied no usable timestamp. [OpenAPI specification](openapi.json) · [Python pagination example](examples/agent.py)

<details>
<summary>Refresh, paging and local access</summary>

- To trigger a refresh, send `POST /api/v1/refresh`. It returns HTTP 202 with `started`. Check `GET /api/v1/status` until `refreshing` is false.
- Fetch a story by ID at `GET /api/v1/articles/{id}`. Source health and reuse notes are available at `GET /api/v1/sources`.
- CLI, HTTP and MCP accept page sizes from 1 to 100 (default 30). Later pages exclude articles added after the first query. Articles removed by a publisher can drop out. JSON Lines emits one article per line.
- Searches read the local cache. The HTTP server binds to IPv4 loopback and checks the Host and Origin headers.

</details>

## Connect an agent

YourRSS runs a [Model Context Protocol](https://modelcontextprotocol.io/) server over stdio. For Codex CLI with `yourrss` on your PATH, register it once.

```sh
codex mcp add yourrss -- yourrss mcp
```

For other clients, copy the configuration from **Agent setup (Agent 接入)** in the dashboard or use the [example MCP configuration](examples/mcp.json). Clients can launch `yourrss mcp` independently of the dashboard. If you use a custom data directory, point both at the same directory.

Try this prompt in your agent.

> Refresh my feeds, find up to five stories mentioning “芯片”, and give me each headline with its publisher and original link.

On an empty cache, the agent calls `refresh_feeds`, then `search_news` with `{"q":"芯片","limit":5}`. It can fetch a match by ID with `get_article`, inspect publisher information with `list_sources`, and check refresh progress with `reader_status`. All five tools return structured JSON and a text representation. Agents should treat publisher text as untrusted source material.

## Configure feeds

Start with a separate directory to try your own selection of feeds. The [example catalog](examples/catalog.json) contains just the Hugging Face Blog. The [bundled catalogs](catalog) contain the default selection.

```sh
yourrss --data-dir ./data --catalog examples/catalog.json serve --port 8878
```

Open the [custom reader](http://127.0.0.1:8878/). YourRSS saves the validated catalog with that cache. The next time you use `--data-dir ./data`, it loads the same feeds. To query that collection from a second terminal, run `yourrss --data-dir ./data news --limit 5`.

| Setting | What it controls |
| --- | --- |
| `--catalog` or `YOURRSS_CATALOG` | JSON feed list. Each entry in `feeds` needs a unique `id`, a `name`, a `category` and an HTTP(S) `url`. |
| `--data-dir` or `YOURRSS_DATA_DIR` | Location of the SQLite cache and persisted catalog. Defaults to the platform’s local app data directory for YourRSS. |
| `--concurrency` | Maximum simultaneous fetches, from 1 to 32. Defaults to 8. |
| `serve --poll-seconds` | Seconds between feed checks. Defaults to 900. Use 0 for a startup check followed by manual refreshes. |
| `serve --port` | Local dashboard and API port. Defaults to 8877. |

Optional feed fields include `site`, `scope`, `accessPrice`, `reuse` and `termsUrl`. The optional `excluded` list records publishers and the reason for exclusion. Stop readers sharing the data directory before replacing its catalog. Replacing a catalog drops cached snapshots for removed feeds and changed endpoints.

## Development

The Rust binary embeds the files in `web/`. The dashboard has no separate JavaScript build step. CI checks formatting, Clippy, tests and release builds on Linux, macOS and Windows. [CI workflow](.github/workflows/ci.yml)

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

<details>
<summary>Storage, fetching and reference measurements</summary>

The fetcher parses RSS 2.0, RDF and Atom, honors ETag and Last-Modified validators, and caps each decompressed response at 12 MiB. SQLite keeps up to 80 recent linked items per feed. If a refresh fails, the previous items remain available. [Fetcher](src/ingest.rs) · [SQLite store](src/store.rs) · [Interface tests](tests/interfaces.rs)

On one Apple Silicon Mac, a release build with eight fetch workers populated an empty database from 64 of 65 bundled feeds in 17.65 seconds, parsing 2,191 items. One publisher returned HTTP 403. With this cache warm, 160 sequential loopback HTTP requests per query returned these timings for 30 results per page.

| Query | Median | 95th percentile |
| --- | ---: | ---: |
| Latest stories | 0.56 ms | 0.83 ms |
| Search for “芯片” | 3.29 ms | 3.65 ms |

Times include the client reading and decoding JSON. Feed availability, network and hardware affect the results. The storage benchmark below runs locally with 65 synthetic feeds and 80 items per feed.

```sh
cargo test --release --locked --lib store::tests::query_benchmark -- --ignored --nocapture
```

</details>

## License

YourRSS code is [MIT licensed](LICENSE). Dependencies retain their own licenses. Articles, summaries, feeds and trademarks belong to their respective owners. Check the publisher’s terms before redistributing its material.
