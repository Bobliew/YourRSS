# YourRSS

[English](README.md) · 简体中文

YourRSS 是供人和 Agent 共用的本地 RSS / Atom 阅读器。一个 Rust 可执行文件提供响应式中英文看板、JSON API、命令行和 MCP 服务。四种入口共用 SQLite 数据库，报道保留原文链接、来源 ID 和发布方提供的时间。

## 看板导览

**新闻收件箱**支持按主题或发布方筛选。这次云端截图记录的是首次刷新后缓存为空的状态。

<img src="docs/screenshots/news.png" alt="桌面新闻收件箱及筛选栏" width="900">

**移动收件箱**将主题和来源选择器放在报道列表上方。

<img src="docs/screenshots/mobile.png" alt="手机上的新闻收件箱" width="320">

**订阅源目录**列出频道分类、抓取状态和条目数，展开频道即可查看详情。

<img src="docs/screenshots/sources.png" alt="订阅频道和抓取状态" width="900">

**Agent 接入**提供当前实例的 MCP 配置，让 Agent 查询同一份新闻缓存。

<img src="docs/screenshots/agents.png" alt="本地 Agent 的接入配置" width="900">

## 在本地运行

安装 Rust 1.93 或更高版本，在项目目录执行：

```sh
cargo install --path . --locked
yourrss serve
```

打开[本地看板](http://127.0.0.1:8877/)。首次启动会抓取 65 个公共频道，每个频道抓取完成后即可浏览其报道。后续访问会使用本地缓存。在页头点击 **English** 或 **中文** 即可切换语言，浏览器会记住选择。报道和发布方内容保留原文。

在「订阅源」中查看各源的健康状态、费用、使用条款和未接入的发布方。在「Agent 接入」中复制包含实际可执行文件路径和数据目录的 MCP 配置。

macOS 用户可先执行 `cargo build --release --locked`，再从 Finder 双击[启动脚本](scripts/start-mac.command)，使用期间保持终端窗口打开。所有受支持的平台也可从源码目录执行 `cargo run --release --locked -- serve`。

## 连接 Agent

### 通过 stdio 使用 MCP

优先使用看板生成的配置。接受 `mcpServers` 的客户端也可使用以下配置：

```json
{"mcpServers":{"yourrss":{"command":"yourrss","args":["mcp"]}}}
```

如果客户端的 PATH 与终端不同，请填写可执行文件的绝对路径。MCP 进程可以独立运行。Codex CLI 用户可执行 `codex mcp add yourrss -- yourrss mcp`。其他客户端选择 stdio 传输，命令填写 `yourrss`，参数填写 `mcp`。使用自定义数据目录时，各客户端须使用同一个 `--data-dir`。

| 工具 | 用途 |
| --- | --- |
| `reader_status` | 查看缓存大小、健康来源和刷新进度。 |
| `refresh_feeds` | 抓取到期订阅并等待本批结束。如果其他进程正在刷新，可查询状态。 |
| `list_sources` | 获取来源 ID、分类、范围、健康状态及使用条款。 |
| `search_news` | 用 `q`、`source`、`category` 或 `scope` 筛选，按 `limit` 和 `cursor` 分页。 |
| `get_article` | 按稳定 ID 读取缓存中的报道。 |

首次使用先调用 `refresh_feeds`，再用 `{"q":"芯片","limit":5}` 调用 `search_news`，引用每条结果的 `url`。工具返回结构化 JSON 和兼容旧客户端的文本。标题和摘要来自外部发布方，应按不可信内容处理。缺少 `publishedAt` 表示来源未提供可用时间。

### HTTP 与命令行

启动看板后可查看 [OpenAPI 定义](http://127.0.0.1:8877/openapi.json)。查询读取本地数据。

```sh
curl -G http://127.0.0.1:8877/api/v1/articles --data-urlencode 'q=芯片' --data 'limit=5'
curl http://127.0.0.1:8877/api/v1/sources
curl -X POST http://127.0.0.1:8877/api/v1/refresh
```

刷新接口返回 HTTP 202 和 `started`，可轮询 `/api/v1/status` 直到 `refreshing` 为 false。按 ID 读取 `/api/v1/articles/{id}`，或从 `/api/v1/integrations` 获取本机 MCP 设置。HTTP 服务绑定 IPv4 回环地址并校验 Host 和 Origin。

```sh
yourrss refresh
yourrss news --q "芯片" --limit 5
yourrss news --source techflow --limit 20 --jsonl
yourrss sources
yourrss status
```

命令成功时数据写入标准输出，诊断信息写入标准错误。JSON 分页包含 `items`、`nextCursor`、`total`。在 HTTP、CLI 或 MCP 中使用相同筛选条件和返回的游标继续翻页。每页 1 至 100 条，默认 30 条。后续页排除第一页查询后新增的条目，发布方撤下的报道可能消失。JSON Lines 仅输出报道对象。[Python 示例](examples/agent.py)演示了分页与引用。

## 配置订阅与存储

```sh
yourrss --data-dir ./data --catalog examples/catalog.json serve
yourrss --data-dir ./data news --limit 5
```

目录的 `feeds` 数组中，每项需要唯一的 `id`、名称 `name`、分类 `category` 和 HTTP(S) 地址 `url`。可选字段包括 `site`、`scope`、`accessPrice`、`reuse` 和 `termsUrl`。`excluded` 可记录未接入的来源及原因。参见[最小示例](examples/catalog.json)和[内置目录](catalog)。

首次指定 `--catalog` 会将校验后的目录保存到所选数据目录，后续启动自动复用。替换目录会移除已删除或端点已变更的来源快照。不同收藏可使用独立目录。更换目录前请停止其他长期运行的阅读器，以便重启时加载新配置。也可设置 `YOURRSS_CATALOG` 和 `YOURRSS_DATA_DIR`。默认使用系统的本地应用数据目录；共用缓存时，让看板、CLI 和 MCP 指向相同目录。

默认每 900 秒检查一次，抓取并发数为 8。可用 `yourrss --concurrency 6 serve --poll-seconds 1200` 调整。间隔为零时启动只检查一次，之后手动刷新。`--port` 可更换本地监听端口。

## 实现与验证

抓取器负责并发 HTTP、RSS 2.0、RDF、Atom 解析和文本清理。SQLite 使用 WAL、按源原子更新快照和索引分页。引擎协调跨进程刷新，并将阻塞数据库操作移出异步执行器。前端资源嵌入程序，无需 CDN 或 JavaScript 构建步骤。

每个频道最多保留近期 80 条带链接的记录。抓取使用 ETag 和 Last-Modified，遵循发布方的缓存和重试窗口，每个响应解压后上限为 12 MiB。失败时保留最近成功缓存并记录错误。支持按标题、摘要、来源名及单个汉字检索。

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --release --locked --lib store::tests::query_benchmark -- --ignored --nocapture
```

测试以本地样例覆盖订阅格式、条件请求、排序、UTF-8、缓存恢复和各接口的一致性。存储基准生成 65 个频道，每个含 80 条记录，测量缓存预热后的 30 条分页查询。CI 在 Linux、macOS 和 Windows 上检查并编译原生发布版本。

### 参考测量

在一台 Apple Silicon Mac 上，发布版以 8 个工作线程从空库抓取 65 个内置来源，17.65 秒内成功读取 64 个，解析 2,191 条。Glassnode 返回 HTTP 403。可用性和耗时随网络与发布方而变化。

预热后，每种查询复用连接并依次请求本机 HTTP 接口 160 次，每页 30 条。时间线的中位耗时为 0.56 ms，p95 为 0.83 ms；搜索「芯片」分别为 3.29 ms 和 3.65 ms。测量包含客户端读取和解析 JSON 的时间，不含上游抓取和浏览器渲染。

## 许可与内容权利

程序代码使用 [MIT 许可证](LICENSE)，依赖保留各自许可。报道、摘要、商标与订阅内容的权利归各自所有者。源码包含端点元数据和合成测试样例，实时缓存保存在本机。目录中的条款是审核当时的记录，重新分发前请向发布方确认。YourRSS 为独立项目。
