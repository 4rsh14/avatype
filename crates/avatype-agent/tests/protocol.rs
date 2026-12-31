//! MCP protocol integration: spawn the real binaries over STDIO,
//! initialize, list tools/resources/prompts, call tools, verify the
//! confirm gate, root restriction and strict argument validation,
//! then clean shutdown on EOF and on SIGTERM. Both the primary
//! `avatype-agent mcp` and the deprecated bare `avatype-mcp` alias
//! must behave identically apart from the reported server name.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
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
    fn initialize(&mut self, expected_name: &str) {
        let init = self.request(
            "initialize",
            serde_json::json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "avatype-test", "version": "0"}
            }),
        );
        assert_eq!(init["result"]["serverInfo"]["name"], expected_name);
        self.send(serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
    }
}

fn temp_data_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "avatype-agent-it-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir_all(dir.join("root")).unwrap();
    dir
}

fn spawn(bin: &str, args: &[&str], data_dir: &Path) -> Client {
    let mut child = Command::new(bin)
        .args(args)
        .env("AVATYPE_DATA_DIR", data_dir)
        .env_remove("AVATYPE_AGENT_CONFIG")
        .env_remove("AVATYPE_AGENT_ROOTS")
        .env_remove("AVATYPE_MCP_ROOTS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn agent binary");
    let stdin = child.stdin.take().unwrap();
    let stdout = BufReader::new(child.stdout.take().unwrap());
    Client {
        child,
        stdin,
        stdout,
        next_id: 0,
    }
}

fn exercise_session(client: &mut Client, outside_path: &Path) {
    let tools = client.request("tools/list", serde_json::json!({}));
    let names: Vec<&str> = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert_eq!(names.len(), 32, "tools: {names:?}"); // +gpu_status (0.5.3)
    for expected in [
        "transcribe_media",
        "create_subtitles",
        "translate_subtitles",
        "export_subtitles",
        "mux_subtitles",
        "get_job_status",
        "cancel_job",
        "retry_job",
        "format_text",
        "detect_intent",
        "language_availability",
        "validate_theme",
        "list_theme_presets",
        "apply_theme",
        "export_theme",
        "gpu_status",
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

    // Representative successful tool calls.
    let models = client.request(
        "tools/call",
        serde_json::json!({"name": "list_models", "arguments": {}}),
    );
    assert_ne!(models["result"]["isError"], true, "list_models: {models}");
    let langs = client.request(
        "tools/call",
        serde_json::json!({"name": "list_supported_languages", "arguments": {}}),
    );
    assert_ne!(langs["result"]["isError"], true, "languages: {langs}");

    // 0.5.0 core tools: verbatim is byte-identical, intent
    // detection and registry availability answer read-only.
    let raw = "سلام API  test\nline two";
    let verbatim = client.request(
        "tools/call",
        serde_json::json!({"name": "format_text", "arguments": {"text": raw, "intent": "verbatim"}}),
    );
    assert_ne!(
        verbatim["result"]["isError"], true,
        "format_text: {verbatim}"
    );
    let verbatim_text = verbatim["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        verbatim_text.contains("سلام API  test"),
        "verbatim must be byte-identical: {verbatim_text}"
    );
    let detected = client.request(
        "tools/call",
        serde_json::json!({"name": "detect_intent", "arguments": {"text": "hello world"}}),
    );
    assert_ne!(
        detected["result"]["isError"], true,
        "detect_intent: {detected}"
    );
    let avail = client.request(
        "tools/call",
        serde_json::json!({"name": "language_availability", "arguments": {"language": "fa"}}),
    );
    assert_ne!(avail["result"]["isError"], true, "availability: {avail}");
    let avail_text = avail["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        avail_text.contains("en-fa"),
        "fa must be covered by en-fa pack: {avail_text}"
    );
    let bad_intent = client.request(
        "tools/call",
        serde_json::json!({"name": "format_text", "arguments": {"text": "x", "intent": "poem"}}),
    );
    assert_eq!(bad_intent["result"]["isError"], true);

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

    // Invalid input: unknown argument, wrong type, unknown tool,
    // missing required prompt argument — all refused, no crash.
    let unknown_arg = client.request(
        "tools/call",
        serde_json::json!({"name": "list_models", "arguments": {"bogus": 1}}),
    );
    assert_eq!(unknown_arg["result"]["isError"], true);
    let wrong_type = client.request(
        "tools/call",
        serde_json::json!({"name": "remove_model", "arguments": {"pack_id": "en-fa", "confirm": "yes"}}),
    );
    assert_eq!(wrong_type["result"]["isError"], true);
    let unknown_tool = client.request(
        "tools/call",
        serde_json::json!({"name": "run_shell", "arguments": {"cmd": "id"}}),
    );
    assert!(
        unknown_tool.get("error").is_some(),
        "unknown tool: {unknown_tool}"
    );
    let bad_prompt = client.request(
        "prompts/get",
        serde_json::json!({"name": "transcribe_media", "arguments": {}}),
    );
    assert!(
        bad_prompt.get("error").is_some(),
        "bad prompt: {bad_prompt}"
    );
}

#[test]
fn agent_mcp_stdio_end_to_end() {
    let data_dir = temp_data_dir("agent");
    let root_dir = data_dir.join("root");
    let outside_path = data_dir.join("outside.mp4");
    std::fs::write(&outside_path, b"not media").unwrap();
    let mut client = spawn(
        env!("CARGO_BIN_EXE_avatype-agent"),
        &["mcp", "--root", root_dir.to_str().unwrap()],
        &data_dir,
    );
    client.initialize("avatype-agent");
    exercise_session(&mut client, &outside_path);
    // Clean shutdown on client disconnect (stdin EOF).
    drop(client.stdin);
    let status = client.child.wait().expect("wait for avatype-agent");
    assert!(status.success(), "clean exit expected, got {status}");
    let _ = std::fs::remove_dir_all(&data_dir);
}

#[test]
fn mcp_alias_stdio_end_to_end_unchanged() {
    let data_dir = temp_data_dir("alias");
    let root_dir = data_dir.join("root");
    let outside_path = data_dir.join("outside.mp4");
    std::fs::write(&outside_path, b"not media").unwrap();
    // Bare alias invocation with only legacy flags, exactly as
    // pre-0.5.0 MCP client configs launch it.
    let mut client = spawn(
        env!("CARGO_BIN_EXE_avatype-mcp"),
        &["--root", root_dir.to_str().unwrap()],
        &data_dir,
    );
    client.initialize("avatype-mcp");
    exercise_session(&mut client, &outside_path);
    drop(client.stdin);
    let status = client.child.wait().expect("wait for avatype-mcp");
    assert!(status.success(), "clean exit expected, got {status}");
    let _ = std::fs::remove_dir_all(&data_dir);
}

#[cfg(unix)]
#[test]
fn agent_mcp_sigterm_graceful_shutdown() {
    let data_dir = temp_data_dir("sigterm");
    let root_dir = data_dir.join("root");
    let mut client = spawn(
        env!("CARGO_BIN_EXE_avatype-agent"),
        &["serve", "--root", root_dir.to_str().unwrap()],
        &data_dir,
    );
    client.initialize("avatype-agent");
    let pid = client.child.id().to_string();
    let killed = Command::new("kill").args(["-TERM", &pid]).status().unwrap();
    assert!(killed.success());
    let status = client.child.wait().expect("wait after SIGTERM");
    assert!(status.success(), "graceful exit 0 expected, got {status}");
    let _ = std::fs::remove_dir_all(&data_dir);
}
