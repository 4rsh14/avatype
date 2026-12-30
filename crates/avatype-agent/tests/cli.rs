//! Agent CLI integration: help/version, JSON envelope, structured
//! errors + exit codes, config precedence, destructive-action gate.
//! Runs the real binary with an isolated data dir; no model
//! downloads, no network.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn data_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "avatype-agent-cli-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(bin: &str, args: &[&str], data: &Path) -> Output {
    Command::new(bin)
        .args(args)
        .env("AVATYPE_DATA_DIR", data)
        .env_remove("AVATYPE_AGENT_CONFIG")
        .env_remove("AVATYPE_AGENT_ROOTS")
        .env_remove("AVATYPE_MCP_ROOTS")
        .env_remove("AVATYPE_MODEL_DIR")
        .output()
        .expect("run agent binary")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}
fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

#[test]
fn help_version_and_unknown_command() {
    let data = data_dir("help");
    let agent = env!("CARGO_BIN_EXE_avatype-agent");

    let help = run(agent, &["--help"], &data);
    assert!(help.status.success());
    assert!(stdout(&help).contains("avatype-agent mcp") || stdout(&help).contains("mcp | serve"));

    let version = run(agent, &["--version"], &data);
    assert!(version.status.success());
    assert!(stdout(&version).starts_with(&format!("avatype-agent {}", env!("CARGO_PKG_VERSION"))));

    let alias_version = run(env!("CARGO_BIN_EXE_avatype-mcp"), &["--version"], &data);
    assert!(alias_version.status.success());
    assert!(stdout(&alias_version).contains("deprecated"));

    let unknown = run(agent, &["bogus"], &data);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stderr(&unknown).contains("error[usage]"));

    let unknown_json = run(agent, &["--json", "bogus"], &data);
    assert_eq!(unknown_json.status.code(), Some(2));
    let err: serde_json::Value = serde_json::from_str(stderr(&unknown_json).trim()).unwrap();
    assert_eq!(err["schema"], "avatype-agent/v1");
    assert_eq!(err["error"]["code"], "usage");
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn json_envelope_for_read_only_commands() {
    let data = data_dir("json");
    let agent = env!("CARGO_BIN_EXE_avatype-agent");

    let version = run(agent, &["--json", "version"], &data);
    assert!(version.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout(&version)).unwrap();
    assert_eq!(v["schema"], "avatype-agent/v1");
    assert_eq!(v["command"], "version");
    assert_eq!(v["data"]["name"], "avatype-agent");

    let langs = run(agent, &["languages", "--json"], &data);
    assert!(langs.status.success(), "stderr: {}", stderr(&langs));
    let v: serde_json::Value = serde_json::from_str(&stdout(&langs)).unwrap();
    assert_eq!(v["data"]["count"], 73);

    let models = run(agent, &["--json", "models", "list"], &data);
    assert!(models.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout(&models)).unwrap();
    assert_eq!(v["data"]["count"], 38);

    let status = run(agent, &["--json", "status"], &data);
    assert!(status.status.success(), "stderr: {}", stderr(&status));
    let v: serde_json::Value = serde_json::from_str(&stdout(&status)).unwrap();
    assert_eq!(v["data"]["mcp"]["listener"], false);
    assert_eq!(v["data"]["telemetry"], false);
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn destructive_and_invalid_inputs_are_refused() {
    let data = data_dir("gates");
    let agent = env!("CARGO_BIN_EXE_avatype-agent");

    // Delete without --confirm: usage error, nothing removed.
    let refused = run(agent, &["models", "delete", "en-fa"], &data);
    assert_eq!(refused.status.code(), Some(2));
    assert!(stderr(&refused).contains("--confirm"));

    // Typo'd flag must not be silently ignored.
    let typo = run(agent, &["models", "delete", "en-fa", "--confrim"], &data);
    assert_eq!(typo.status.code(), Some(2));

    // Unknown pack: structured not_found, exit 1.
    let unknown_pack = run(
        agent,
        &["--json", "models", "status", "no-such-pack"],
        &data,
    );
    assert_eq!(unknown_pack.status.code(), Some(1));
    let err: serde_json::Value = serde_json::from_str(stderr(&unknown_pack).trim()).unwrap();
    assert_eq!(err["error"]["code"], "not_found");

    // Transcribe a missing file: typed error, not a panic.
    let missing = run(
        agent,
        &["--json", "transcribe", "/nonexistent/nope.wav"],
        &data,
    );
    assert!(!missing.status.success());
    let err: serde_json::Value = serde_json::from_str(stderr(&missing).trim()).unwrap();
    assert!(err["error"]["code"].is_string());
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn config_file_and_flag_precedence() {
    let data = data_dir("config");
    let agent = env!("CARGO_BIN_EXE_avatype-agent");
    let cfg = data.join("agent.json");
    // Serialize properly: a raw Windows path (C:\Users\...) is
    // not valid JSON string content.
    std::fs::write(
        &cfg,
        serde_json::json!({
            "data_dir": data.join("from-file").to_string_lossy(),
            "roots": ["/media"],
        })
        .to_string(),
    )
    .unwrap();

    // File values apply (env data dir removed for this run by
    // pointing AVATYPE_DATA_DIR at the same place would mask it, so
    // run with a clean env instead).
    let out = Command::new(agent)
        .args([
            "--json",
            "--config",
            cfg.to_str().unwrap(),
            "config",
            "show",
        ])
        .env_remove("AVATYPE_DATA_DIR")
        .env_remove("AVATYPE_AGENT_CONFIG")
        .env_remove("AVATYPE_AGENT_ROOTS")
        .env_remove("AVATYPE_MCP_ROOTS")
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["data"]["data_dir"]["source"], "config_file");
    assert_eq!(v["data"]["roots"]["source"], "config_file");

    // Flag beats file.
    let flag_dir = data.join("from-flag");
    let out = Command::new(agent)
        .args([
            "--json",
            "--config",
            cfg.to_str().unwrap(),
            "--data-dir",
            flag_dir.to_str().unwrap(),
            "config",
            "show",
        ])
        .env_remove("AVATYPE_DATA_DIR")
        .env_remove("AVATYPE_AGENT_CONFIG")
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", stderr(&out));
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["data"]["data_dir"]["source"], "flag");
    assert_eq!(
        v["data"]["data_dir"]["value"],
        flag_dir.to_string_lossy().as_ref()
    );

    // Missing explicit config and malformed config are errors.
    let missing = run(
        agent,
        &["--config", "/nonexistent/agent.json", "status"],
        &data,
    );
    assert_eq!(missing.status.code(), Some(2));
    let bad = data.join("bad.json");
    std::fs::write(&bad, r#"{"telemetry": true}"#).unwrap();
    let malformed = run(agent, &["--config", bad.to_str().unwrap(), "status"], &data);
    assert_eq!(malformed.status.code(), Some(2));
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn format_and_registry_commands() {
    let data = data_dir("format");
    let agent = env!("CARGO_BIN_EXE_avatype-agent");

    // Verbatim is byte-identical (human mode prints text only).
    let raw = "سلام API  test";
    let verbatim = run(agent, &["format", "--intent", "verbatim", raw], &data);
    assert!(verbatim.status.success(), "stderr: {}", stderr(&verbatim));
    assert_eq!(stdout(&verbatim).trim_end_matches('\n'), raw);

    // JSON envelope carries intent/detected/note.
    let bullets = run(
        agent,
        &["--json", "format", "--intent", "bullets", "one. two."],
        &data,
    );
    assert!(bullets.status.success(), "stderr: {}", stderr(&bullets));
    let v: serde_json::Value = serde_json::from_str(&stdout(&bullets)).unwrap();
    assert_eq!(v["command"], "format");
    assert_eq!(v["data"]["intent"], "bullets");
    assert_eq!(v["data"]["detected"], false);

    // Unknown intent is a usage error.
    let bad = run(agent, &["format", "--intent", "poem", "x"], &data);
    assert_eq!(bad.status.code(), Some(2));

    // Registry: 38 packs, fa covered by en-fa.
    let registry = run(agent, &["--json", "registry"], &data);
    assert!(registry.status.success(), "stderr: {}", stderr(&registry));
    let v: serde_json::Value = serde_json::from_str(&stdout(&registry)).unwrap();
    assert_eq!(v["data"]["packs"].as_array().unwrap().len(), 38);
    let fa = run(agent, &["--json", "registry", "--language", "fa"], &data);
    assert!(fa.status.success(), "stderr: {}", stderr(&fa));
    let v: serde_json::Value = serde_json::from_str(&stdout(&fa)).unwrap();
    assert_eq!(v["data"]["code"], "fa");
    assert!(
        v["data"]["covering_packs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "en-fa"),
        "fa covering packs: {v}"
    );
    let _ = std::fs::remove_dir_all(&data);
}
