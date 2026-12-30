//! AvaType standalone agent (0.5.0): one library behind two thin
//! binaries.
//!
//! - `avatype-agent` — primary. CLI subcommands (`transcribe`,
//!   `models`, `languages`, `status`, `config`, `jobs`, …) plus
//!   `avatype-agent mcp` for the STDIO MCP server.
//! - `avatype-mcp` — deprecated alias keeping the pre-0.5.0 contract:
//!   bare invocation starts the STDIO MCP server with the legacy
//!   `--root` / `--data-dir` flags, so existing MCP client configs
//!   keep working unchanged.
//!
//! No GUI, no daemon, no network listener, no telemetry. The only
//! transports are the terminal and MCP over stdin/stdout. All real
//! work is delegated to `avatype-media` / `avatype-core`; this crate
//! is argument parsing, configuration, output shaping and the MCP
//! protocol surface only.

pub mod cli;
pub mod config;
pub mod mcp;

/// Which binary name the process was launched as. Decided by the
/// thin `main` in each `src/bin/*.rs`, never guessed from argv[0],
/// so renaming/copying a binary cannot silently change behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Agent,
    McpAlias,
}

impl Mode {
    pub fn binary_name(self) -> &'static str {
        match self {
            Mode::Agent => "avatype-agent",
            Mode::McpAlias => "avatype-mcp",
        }
    }
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
