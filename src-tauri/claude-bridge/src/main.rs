//! `limitloom-claude-bridge [--quiet]`
//!
//! Reads one Claude Code status line payload from stdin. It never fails the caller:
//! every problem ends in exit code 0 without output.

use std::io::{self, Write};

use claude_bridge::{Bridge, read_reading, render_line};
use jiff::Timestamp;

fn main() {
    let captured_at = Timestamp::now();
    let quiet = std::env::args_os().skip(1).any(|arg| arg == "--quiet");
    let reading = read_reading(io::stdin().lock());

    let (Some(reading), Some(bridge)) = (reading, Bridge::for_current_user()) else {
        return;
    };
    let Some(config) = bridge.config().filter(|config| config.enabled) else {
        return;
    };
    if !quiet {
        let line = render_line(&config.line, &reading);
        if !line.is_empty() {
            let _ = writeln!(io::stdout(), "{line}");
        }
    }
    let _ = bridge.record(reading, captured_at);
}
