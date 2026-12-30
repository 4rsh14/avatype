//! Deprecated alias binary (pre-0.5.0 name). Bare invocation serves
//! MCP over STDIO exactly as before; see `avatype_agent::cli`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(avatype_agent::cli::run(
        avatype_agent::Mode::McpAlias,
        &args,
    ));
}
