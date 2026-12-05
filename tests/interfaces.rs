use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    path::Path,
    process::{Child, Command, Stdio},
    time::Duration,
};
use yourrss::{
    catalog::Catalog,
    model::{Article, FetchResult},
    store::Store,
};

const BIN: &str = env!("CARGO_BIN_EXE_yourrss");

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn command(dir: &Path) -> Command {
    let mut cmd = Command::new(BIN);
    cmd.args(["--data-dir"])
        .arg(dir)
        .env_remove("YOURRSS_CATALOG");
    cmd
}

fn cli(dir: &Path, args: &[&str]) -> Value {
    let out = command(dir).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
fn http(addr: SocketAddr, method: &str, path: &str, origin: &str) -> (u16, String) {
    let mut socket = TcpStream::connect_timeout(&addr, Duration::from_secs(5)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(
        socket,
        "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n{origin}\r\n"
    )
    .unwrap();
    let mut raw = String::new();
    socket.read_to_string(&mut raw).unwrap();
    let (headers, body) = raw.split_once("\r\n\r\n").unwrap();
    (
        headers.split_whitespace().nth(1).unwrap().parse().unwrap(),
        body.to_owned(),
    )
}

#[test]
fn cli_http_and_mcp_share_the_same_persisted_catalog_and_records() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let cfg = dir.join("custom.json");
    fs::write(&cfg,r#"{"feeds":[{"id":"example","name":"Example","url":"http://127.0.0.1:1/feed","category":"Technology"}]}"#).unwrap();
    let first = cli(dir, &["--catalog", cfg.to_str().unwrap(), "status"]);
    assert_eq!(first["sources"], 1);
    fs::remove_file(&cfg).unwrap();
    let catalog = Catalog::load(Some(&dir.join("catalog.json"))).unwrap();
    let store = Store::open(&dir.join("news.sqlite3"), &catalog.feeds).unwrap();
    let item = Article {
        id: "doc1".into(),
        source_id: "example".into(),
        title: "A local feed".into(),
        summary: "跨平台测试".into(),
        url: "https://example.org/article".into(),
        published_at: None,
    };
    store
        .save(
            "example",
            &FetchResult::Updated {
                items: vec![item],
                etag: None,
                last_modified: None,
                next_fetch_at: Some("2099-01-01T00:00:00Z".into()),
            },
        )
        .unwrap();
    let from_cli = cli(dir, &["news", "--q", "跨平台", "--limit", "1"]);
    assert_eq!(from_cli["items"][0]["id"], "doc1");

    let mut web = Process(
        command(dir)
            .args(["serve", "--port", "0", "--poll-seconds", "0"])
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut notice = String::new();
    BufReader::new(web.0.stderr.take().unwrap())
        .read_line(&mut notice)
        .unwrap();
    let addr = notice
        .trim()
        .strip_prefix("YourRSS http://")
        .unwrap()
        .trim_end_matches('/')
        .parse()
        .unwrap();
    let (code, body) = http(addr, "GET", "/api/v1/articles?limit=1", "");
    assert_eq!(code, 200);
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), from_cli);
    assert_eq!(http(addr, "GET", "/api/v1/articles?cursor=bad", "").0, 400);
    assert_eq!(http(addr, "GET", "/api/v1/articles/missing", "").0, 404);
    assert_eq!(
        http(
            addr,
            "POST",
            "/api/v1/refresh",
            "Origin: https://example.org\r\n"
        )
        .0,
        403
    );
    let spec: Value = serde_json::from_str(&http(addr, "GET", "/openapi.json", "").1).unwrap();
    assert!(spec["paths"]["/api/v1/refresh"].is_object());
    let config: Value =
        serde_json::from_str(&http(addr, "GET", "/api/v1/integrations", "").1).unwrap();
    let agent = &config["mcp"]["mcpServers"]["yourrss"];
    let args: Vec<_> = agent["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let mut mcp = Process(
        Command::new(agent["command"].as_str().unwrap())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut input = mcp.0.stdin.take().unwrap();
    let mut output = BufReader::new(mcp.0.stdout.take().unwrap());
    fn send(input: &mut impl Write, msg: Value) {
        writeln!(input, "{msg}").unwrap();
        input.flush().unwrap();
    }
    fn read(output: &mut impl BufRead) -> Value {
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    }
    send(
        &mut input,
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"integration-test","version":"1"}}}),
    );
    let hello = read(&mut output);
    assert_eq!(hello["result"]["serverInfo"]["name"], "yourrss");
    send(
        &mut input,
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    send(
        &mut input,
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}),
    );
    assert_eq!(
        read(&mut output)["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    send(
        &mut input,
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"search_news","arguments":{"q":"跨平台","limit":1}}}),
    );
    assert_eq!(read(&mut output)["result"]["structuredContent"], from_cli);
    send(
        &mut input,
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_article","arguments":{"id":"missing"}}}),
    );
    assert_eq!(read(&mut output)["result"]["isError"], true);
    drop(input);
}
