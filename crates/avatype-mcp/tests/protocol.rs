//! MCP protocol integration: spawn the real binary over STDIO,
//! initialize, list tools/resources/prompts, call tools, verify the
//! confirm gate and root restriction, then clean shutdown on EOF.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

struct Client {
    child: Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
    next_id: u64,
}

impl Client {
    fn send(&mut self, value: serde_json::Value) {
        writeln!(self.stdin, "{value}").unwrap();
        self.stdin.flush().unwrap();
    }
    fn request(&mut self, method: &str, params: serde_json::Value) -> serde_json::Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(serde_json::json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        let resp: serde_json::Value = serde_json::from_str(&line)
            .unwrap_or_else(|e| panic!("invalid JSON-RPC response {line:?}: {e}"));
        assert_eq!(resp["id"], id);
        resp
    }
}

#[test]
fn mcp_stdio_end_to_end() {
    let data_dir = std::env::temp_dir().join(format!(
        "avatype-mcp-it-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    // Portable fixtures: a real allowed root and a real file outside it
    // (Unix-only paths like /tmp and /etc/hostname do not exist on Windows).
    let root_dir = data_dir.join("root");
    std::fs::create_dir_all(&root_dir).unwrap();
    let outside_path = data_dir.join("outside.mp4");
    std::fs::write(&outside_path, b"not media").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_avatype-mcp"))
        .arg("--root")
        .arg(&root_dir)
        .env("AVATYPE_DATA_DIR", &data_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn avatype-mcp");
    let stdin = child.stdin.take().unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    let mut client = Client {
        child,
        stdin,
        stdout,
        next_id: 0,
    };

    let init = client.request(
        "initialize",
        serde_json::json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "avatype-test", "version": "0"}
        }),
    );
    assert_eq!(init["result"]["serverInfo"]["name"], "avatype-mcp");
    client.send(serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}));

    let tools = client.request("tools/list", serde_json::json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(names.len(), 24, "tools: {names:?}");
    for expected in [
        "transcribe_media",
        "create_subtitles",
        "translate_subtitles",
        "export_subtitles",
        "mux_subtitles",
        "get_job_status",
        "cancel_job",
        "retry_job",
    ] {
        assert!(names.contains(&expected), "missing tool {expected}");
    }

    let resources = client.request("resources/list", serde_json::json!({}));
    assert_eq!(
        resources["result"]["resources"].as_array().unwrap().len(),
        6
    );
    let prompts = client.request("prompts/list", serde_json::json!({}));
    assert_eq!(prompts["result"]["prompts"].as_array().unwrap().len(), 5);

    let caps = client.request(
        "resources/read",
        serde_json::json!({"uri": "avatype://capabilities"}),
    );
    let text = caps["result"]["contents"][0]["text"].as_str().unwrap();
    assert!(text.contains("\"bundled\": false"), "capabilities: {text}");

    // Destructive tool without confirm must be refused.
    let refused = client.request(
        "tools/call",
        serde_json::json!({"name": "remove_model", "arguments": {"pack_id": "en-fa"}}),
    );
    assert_eq!(refused["result"]["isError"], true);

    // Path outside configured roots must be refused.
    let outside = client.request(
        "tools/call",
        serde_json::json!({"name": "inspect_media", "arguments": {"path": outside_path.to_str().unwrap()}}),
    );
    assert_eq!(outside["result"]["isError"], true);
    assert!(outside["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("path_not_allowed"));

    // Clean shutdown on client disconnect (stdin EOF).
    drop(client.stdin);
    let status = client.child.wait().expect("wait for avatype-mcp");
    assert!(status.success(), "clean exit expected, got {status}");
    let _ = std::fs::remove_dir_all(&data_dir);
}
