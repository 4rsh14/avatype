//! Benchmark helper: read hypothesis lines on stdin, write each one
//! after AvaType's real code-switching/formatting post-processing
//! (casual intent) on stdout. Used by
//! benchmarks/run_codeswitch_benchmark.py so synthetic benchmark
//! pairs go through the actual pipeline, not a reimplementation.

use std::io::{BufRead, Write};

use avatype_core::format::{format_text, FormatProfile, Intent};

fn main() {
    let profile = FormatProfile::with_intent(Intent::Casual);
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line.expect("stdin line");
        let processed = format_text(&line, &profile).text;
        writeln!(stdout, "{processed}").expect("stdout line");
    }
}
