//! Thin entry point: all logic lives in the `avatype_agent` library.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(avatype_agent::cli::run(avatype_agent::Mode::Agent, &args));
}
