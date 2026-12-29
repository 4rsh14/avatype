//! Agent configuration: config file + environment + CLI flags.
//!
//! Precedence (highest first), per setting:
//!   1. CLI flag (`--data-dir`, `--model-dir`, `--root`)
//!   2. Environment (`AVATYPE_DATA_DIR`, `AVATYPE_MODEL_DIR`,
//!      `AVATYPE_AGENT_ROOTS`, legacy `AVATYPE_MCP_ROOTS`)
//!   3. Config file (JSON; `--config <path>`, else
//!      `AVATYPE_AGENT_CONFIG`, else the platform default below —
//!      the default file is only read when it exists, and only by
//!      `avatype-agent`, never by the legacy `avatype-mcp` alias)
//!   4. Built-in defaults (same data/model dirs as the desktop app
//!      and CLI, via `ServiceConfig::local_default`)
//!
//! Default config path: `$XDG_CONFIG_HOME/avatype/agent.json`
//! (Linux), `~/Library/Application Support/AvaType/agent.json`
//! (macOS), `%APPDATA%\AvaType\agent.json` (Windows).
//!
//! Config file shape (unknown keys and wrong types are errors, so
//! typos cannot silently do nothing):
//! ```json
//! {
//!   "data_dir": "/path/to/data",
//!   "model_dir": "/path/to/models",
//!   "roots": ["/path/to/media"]
//! }
//! ```
//! No secrets belong in this file; translation API keys stay in
//! environment variables named per request, as before.

use std::path::{Path, PathBuf};

use avatype_media::error::MediaError;
use avatype_media::ServiceConfig;
use serde_json::Value;

use crate::Mode;

/// CLI-flag overrides collected by the argument parser.
#[derive(Clone, Debug, Default)]
pub struct Overrides {
    pub config_path: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
    pub model_dir: Option<PathBuf>,
    pub roots: Vec<PathBuf>,
}

/// Effective configuration plus where each setting came from
/// (`config show` prints this; sources are stable strings).
pub struct Resolved {
    pub service: ServiceConfig,
    pub config_file: Option<PathBuf>,
    pub data_dir_source: &'static str,
    pub model_dir_source: &'static str,
    pub roots_source: &'static str,
}

pub fn default_config_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.is_empty() {
                return PathBuf::from(appdata).join("AvaType").join("agent.json");
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            if !home.is_empty() {
                return PathBuf::from(home).join("Library/Application Support/AvaType/agent.json");
            }
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("avatype").join("agent.json");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/avatype/agent.json")
}

#[derive(Default)]
struct FileConfig {
    data_dir: Option<PathBuf>,
    model_dir: Option<PathBuf>,
    roots: Option<Vec<PathBuf>>,
}

fn parse_file_config(path: &Path) -> Result<FileConfig, MediaError> {
    let raw = std::fs::read_to_string(path).map_err(|e| {
        MediaError::InvalidArgument(format!("cannot read config file {}: {e}", path.display()))
    })?;
    let value: Value = serde_json::from_str(&raw).map_err(|e| {
        MediaError::InvalidArgument(format!(
            "config file {} is not valid JSON: {e}",
            path.display()
        ))
    })?;
    let obj = value.as_object().ok_or_else(|| {
        MediaError::InvalidArgument(format!(
            "config file {} must contain a JSON object",
            path.display()
        ))
    })?;
    let mut out = FileConfig::default();
    for (key, v) in obj {
        match key.as_str() {
            "data_dir" | "model_dir" => {
                let s = v.as_str().filter(|s| !s.is_empty()).ok_or_else(|| {
                    MediaError::InvalidArgument(format!(
                        "config {key} must be a non-empty string path"
                    ))
                })?;
                if key == "data_dir" {
                    out.data_dir = Some(PathBuf::from(s));
                } else {
                    out.model_dir = Some(PathBuf::from(s));
                }
            }
            "roots" => {
                let arr = v.as_array().ok_or_else(|| {
                    MediaError::InvalidArgument(
                        "config roots must be an array of string paths".into(),
                    )
                })?;
                let mut roots = Vec::new();
                for item in arr {
                    let s = item.as_str().filter(|s| !s.is_empty()).ok_or_else(|| {
                        MediaError::InvalidArgument(
                            "config roots entries must be non-empty strings".into(),
                        )
                    })?;
                    roots.push(PathBuf::from(s));
                }
                out.roots = Some(roots);
            }
            other => {
                return Err(MediaError::InvalidArgument(format!(
                    "unknown config key {other:?} in {} (allowed: data_dir, model_dir, roots)",
                    path.display()
                )));
            }
        }
    }
    Ok(out)
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn env_roots() -> Option<Vec<PathBuf>> {
    for name in ["AVATYPE_AGENT_ROOTS", "AVATYPE_MCP_ROOTS"] {
        if let Some(v) = std::env::var_os(name) {
            if !v.is_empty() {
                let roots: Vec<PathBuf> = std::env::split_paths(&v).collect();
                if !roots.is_empty() {
                    return Some(roots);
                }
            }
        }
    }
    None
}

/// Resolve effective configuration. `for_mcp` selects the MCP
/// filesystem-scope default: the server is restricted to the
/// current directory when no roots are configured anywhere (legacy
/// `avatype-mcp` behaviour); plain CLI commands run as the local
/// user unrestricted unless roots were explicitly configured.
pub fn resolve(mode: Mode, overrides: &Overrides, for_mcp: bool) -> Result<Resolved, MediaError> {
    // Which config file, if any?
    let (config_file, explicit) = if let Some(p) = &overrides.config_path {
        (Some(p.clone()), true)
    } else if let Some(p) = env_path("AVATYPE_AGENT_CONFIG") {
        (Some(p), true)
    } else if mode == Mode::Agent {
        let p = default_config_path();
        if p.is_file() {
            (Some(p), false)
        } else {
            (None, false)
        }
    } else {
        // Legacy alias: never surprise existing MCP setups with a
        // config file they did not ask for.
        (None, false)
    };
    let file = match &config_file {
        Some(path) => {
            if explicit && !path.is_file() {
                return Err(MediaError::InvalidArgument(format!(
                    "config file {} does not exist",
                    path.display()
                )));
            }
            parse_file_config(path)?
        }
        None => FileConfig::default(),
    };

    let defaults = ServiceConfig::local_default();

    let (data_dir, data_dir_source) = if let Some(p) = &overrides.data_dir {
        (p.clone(), "flag")
    } else if let Some(p) = env_path("AVATYPE_DATA_DIR") {
        (p, "env:AVATYPE_DATA_DIR")
    } else if let Some(p) = file.data_dir {
        (p, "config_file")
    } else {
        (defaults.data_dir, "default")
    };

    let (model_dir, model_dir_source) = if let Some(p) = &overrides.model_dir {
        (Some(p.clone()), "flag")
    } else if let Some(p) = env_path("AVATYPE_MODEL_DIR") {
        (Some(p), "env:AVATYPE_MODEL_DIR")
    } else if let Some(p) = file.model_dir {
        (Some(p), "config_file")
    } else {
        (None, "default")
    };

    let (roots, roots_source) = if !overrides.roots.is_empty() {
        (overrides.roots.clone(), "flag")
    } else if let Some(r) = env_roots() {
        (r, "env")
    } else if let Some(r) = file.roots {
        (r, "config_file")
    } else if for_mcp {
        (
            vec![std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))],
            "default:cwd (mcp)",
        )
    } else {
        (Vec::new(), "none (local user, unrestricted)")
    };

    Ok(Resolved {
        service: ServiceConfig {
            data_dir,
            model_dir,
            allowed_roots: roots,
        },
        config_file,
        data_dir_source,
        model_dir_source,
        roots_source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_config(name: &str, body: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "avatype-agent-config-{}-{}",
            std::process::id(),
            name
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("agent.json");
        std::fs::write(&path, body).unwrap();
        path
    }

    #[test]
    fn config_file_parsed_and_unknown_key_rejected() {
        let ok = temp_config("ok", r#"{"data_dir":"/tmp/x","roots":["/a","/b"]}"#);
        let parsed = parse_file_config(&ok).unwrap();
        assert_eq!(parsed.data_dir, Some(PathBuf::from("/tmp/x")));
        assert_eq!(parsed.roots.unwrap().len(), 2);

        let bad = temp_config("bad", r#"{"roots":"/a"}"#);
        assert!(parse_file_config(&bad).is_err());
        let unknown = temp_config("unknown", r#"{"telemetry":true}"#);
        assert!(parse_file_config(&unknown).is_err());
    }

    #[test]
    fn flag_beats_config_file_and_mcp_defaults_to_cwd() {
        let cfg = temp_config("prec", r#"{"data_dir":"/from/file"}"#);
        let overrides = Overrides {
            config_path: Some(cfg),
            data_dir: Some(PathBuf::from("/from/flag")),
            ..Default::default()
        };
        // Env may leak from the test runner; only assert flag wins
        // over file when env is unset, else flag still wins overall.
        let resolved = resolve(Mode::Agent, &overrides, true).unwrap();
        assert_eq!(resolved.service.data_dir, PathBuf::from("/from/flag"));
        assert_eq!(resolved.data_dir_source, "flag");
        assert!(!resolved.service.allowed_roots.is_empty());
    }

    #[test]
    fn missing_explicit_config_is_an_error() {
        let overrides = Overrides {
            config_path: Some(PathBuf::from("/nonexistent/agent.json")),
            ..Default::default()
        };
        assert!(resolve(Mode::Agent, &overrides, false).is_err());
    }
}
