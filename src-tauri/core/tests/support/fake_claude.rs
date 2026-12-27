//! Stand-in for Claude Code. The `claude` file in the `CODEX_HOME` directory selects the
//! state, and every command is appended to `claude.log` there.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

fn main() {
    let home = PathBuf::from(std::env::var_os("CODEX_HOME").unwrap());
    let state = fs::read_to_string(home.join("claude")).unwrap_or_default();
    let command = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("claude.log"))
        .unwrap();
    writeln!(log, "{command}").unwrap();
    assert!(std::env::var_os("ANTHROPIC_API_KEY").is_none());
    match command.as_str() {
        "auth status" => std::process::exit(i32::from(state == "signed-out")),
        "auth login --claudeai" => {
            while !home.join("browser").exists() {
                thread::sleep(Duration::from_millis(20));
            }
            fs::write(home.join("claude"), "").unwrap();
            return;
        }
        command => assert!(
            command.starts_with("-p --input-format stream-json"),
            "{command}"
        ),
    }
    // Ends only once the client closes stdin, like the original.
    let request = std::io::read_to_string(std::io::stdin()).unwrap();
    writeln!(log, "{}", request.trim()).unwrap();
    assert!(request.contains(r#""subtype":"get_usage""#) && request.lines().count() == 1);
    let answer = |report: &str| {
        println!(
            r#"{{"type":"control_response","response":{{"subtype":"success","request_id":"usage","response":{report}}}}}"#
        );
    };
    match state.as_str() {
        "old" => std::process::exit(1),
        "garbage" => println!("SECRET not json"),
        "offline" => {
            answer(r#"{"subscription_type":"max","rate_limits_available":true,"rate_limits":null}"#)
        }
        "signed-out" | "api-key" => {
            answer(r#"{"subscription_type":null,"rate_limits_available":false,"rate_limits":null}"#)
        }
        _ => answer(
            r#"{"subscription_type":"max","rate_limits_available":true,"rate_limits":{"five_hour":{"utilization":23,"resets_at":"2090-01-01T00:00:00Z"},"seven_day":{"utilization":41,"resets_at":"2090-01-05T00:00:00Z"}}}"#,
        ),
    }
}
