# YourRSS

用浏览器读 RSS 和 Atom 订阅，用命令行或 AI 助手检索同一份新闻。YourRSS 把阅读界面、JSON API、CLI 和 MCP 服务装进一个 Rust 可执行文件。报道缓存在本机 SQLite 中，每条都保留原文链接，方便回到发布方核实和引用。

[![持续集成](https://github.com/Bobliew/YourRSS/actions/workflows/ci.yml/badge.svg)](https://github.com/Bobliew/YourRSS/actions/workflows/ci.yml) · [Rust 1.93+](Cargo.toml) · [MIT 许可证](LICENSE)

[English](README.md) · **简体中文**

[快速开始](#快速开始) · [命令行与 HTTP API](#命令行与-http-api) · [连接 AI 助手](#连接-ai-助手) · [自定义订阅源](#自定义订阅源)

![YourRSS 桌面新闻收件箱，左侧可按主题浏览，右侧可筛选和阅读报道](docs/screenshots/inbox-demo.png)

*图为[双语界面预览版](https://github.com/Bobliew/YourRSS/tree/df1f165e8aafae4bef8c9164453f81fc1a698621)的英文收件箱，使用演示订阅数据。主分支的看板使用中文。更多界面可查看[手机收件箱](docs/screenshots/mobile.png)、[订阅源目录](docs/screenshots/sources.png)和 [Agent 接入](docs/screenshots/agents.png)。*

## 快速开始

安装 Rust 1.93 或更高版本，在包含 `Cargo.toml` 的项目目录运行以下命令。

```sh
cargo install --path . --locked
yourrss serve
```

打开[本地新闻收件箱](http://127.0.0.1:8877/)。首次启动时，65 个内置公共频道陆续完成抓取，报道随即出现在收件箱里。再次打开时可以直接读缓存。在「新闻流」按主题、来源或关键词筛选，在「订阅源」查看某个频道的抓取状态和使用条款。报道保留发布方的原文。

从源码直接运行也可以用 `cargo run --release --locked -- serve`。在 macOS 上，执行 `cargo build --release --locked` 后，可从 Finder 双击[启动脚本](scripts/start-mac.command)打开看板。使用期间保持终端打开。

## 命令行与 HTTP API

例如，要找最近收录的五篇芯片报道，可以在终端运行以下命令。命令行直接读写本地数据，可独立于看板运行。

```sh
yourrss refresh
yourrss news --q '芯片' --limit 5
yourrss news --source techflow --limit 20 --jsonl
```

`yourrss sources` 列出可用来源及其 ID，`yourrss status` 显示缓存和刷新状态。普通查询返回 JSON，`--jsonl` 每行输出一条报道，便于接入脚本。

看板运行期间，可以通过 HTTP 查询同一份缓存。

```sh
curl -G http://127.0.0.1:8877/api/v1/articles --data-urlencode 'q=芯片' --data 'limit=5'
```

翻页时保留筛选条件，把上一页的 `nextCursor` 作为 `cursor` 传入。每页默认 30 条，最多 100 条。要触发后台刷新，向 `/api/v1/refresh` 发送 POST 请求，收到 HTTP 202 后通过 `/api/v1/status` 查看进度。服务绑定本机 IPv4 回环地址。完整路由见 [OpenAPI 定义](openapi.json)，分页和原文引用见 [Python 示例](examples/agent.py)。

## 连接 AI 助手

在看板的「Agent 接入」中复制 MCP 配置，其中包含当前可执行文件和数据目录的路径。使用 Codex CLI 且 `yourrss` 已在 PATH 中时，也可以直接注册。

```sh
codex mcp add yourrss -- yourrss mcp
```

其他支持 MCP 的客户端可通过 stdio 启动 `yourrss mcp`。MCP 服务可独立运行。如果看板使用了自定义数据目录，客户端也要传入相同的 `--data-dir`。[JSON 配置示例](examples/mcp.json)

连接后可以问助手：“刷新订阅，找出最近五篇提到芯片的报道，附上来源和原文链接。” 对应的调用顺序是 `refresh_feeds`，然后是 `search_news`，参数为 `{"q":"芯片","limit":5}`。

| MCP 工具 | 适用场景 |
| --- | --- |
| `refresh_feeds` | 检查到期订阅，等待本批抓取结束。 |
| `reader_status` | 查看缓存条数、来源健康状况和刷新进度。 |
| `search_news` | 按关键词、来源、分类或范围搜索，支持游标分页。 |
| `get_article` | 根据搜索结果中的 ID 读取一条缓存报道，引用其 `url`。 |
| `list_sources` | 查找来源 ID、频道分类、抓取状态和使用条款。 |

标题和摘要来自发布方，供助手作为外部素材引用。`publishedAt` 为 `null` 表示来源没有提供可用的发布时间。

## 自定义订阅源

复制[订阅目录示例](examples/catalog.json)，为每个频道填写唯一的 `id`、名称 `name`、分类 `category` 和 HTTP(S) 订阅地址 `url`。下例使用独立的数据目录，适合试读自己的订阅。

```sh
yourrss --data-dir ./data --catalog examples/catalog.json serve --port 8878
```

打开[自定义订阅看板](http://127.0.0.1:8878/)，或另开终端，运行 `yourrss --data-dir ./data news --limit 5` 即可读取这些报道。目录会保存在所选数据目录中，以后启动只需指定同一个 `--data-dir`。替换目录会清理已删除频道和已变更订阅地址的旧快照，更换前应先停止共用该目录的阅读器。

| 设置 | 默认值 | 调整方式 |
| --- | --- | --- |
| 数据位置 | 系统的本地应用数据目录 | `--data-dir` 或 `YOURRSS_DATA_DIR` |
| 订阅目录 | [内置的 65 个频道](catalog) | `--catalog` 或 `YOURRSS_CATALOG` |
| 检查间隔 | 900 秒 | `serve --poll-seconds 1200`，设为 `0` 时仅在启动时自动检查 |
| 并发抓取数 | 8 | `--concurrency 6` |
| 本机端口 | 8877 | `serve --port 3000` |

## 开发与验证

界面资源直接嵌入 Rust 程序。SQLite 按订阅源更新缓存，每个源最多保留 80 条近期带链接的报道。抓取失败时保留上次成功的结果。CI 在 Linux、macOS 和 Windows 上检查格式、运行 Clippy 和测试，并编译发布版本。

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

<details>
<summary>存储基准与参考测量</summary>

存储基准使用 65 个模拟频道，每个频道 80 条报道，测量预热后每页 30 条的查询。

```sh
cargo test --release --locked --lib store::tests::query_benchmark -- --ignored --nocapture
```

另一次在 Apple Silicon Mac 上的实际测量中，发布版使用 8 个工作线程从空库抓取 65 个内置频道，17.65 秒内成功读取 64 个频道，共 2,191 条。Glassnode 当次返回 HTTP 403。结果随网络和发布方状态而变化。

在该缓存上，每种查询复用本机 HTTP 连接，依次读取 160 次，每页 30 条。下表包含客户端读取和解码 JSON 的时间。

| 查询 | 中位数 | 第 95 百分位 |
| --- | ---: | ---: |
| 最近报道 | 0.56 毫秒 | 0.83 毫秒 |
| 搜索“芯片” | 3.29 毫秒 | 3.65 毫秒 |

</details>

## 许可与内容权利

YourRSS 代码使用 [MIT 许可证](LICENSE)。报道、摘要、商标和订阅内容的权利归各自所有者。内置目录记录了整理时可查到的使用条款，重新分发内容前请向发布方确认。
