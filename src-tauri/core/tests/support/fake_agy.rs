//! Stand-in for the Antigravity CLI. The `agy` file in the `CODEX_HOME` directory selects
//! the state, and every command is appended to `agy.log` there.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

fn main() {
    let home = PathBuf::from(std::env::var_os("CODEX_HOME").unwrap());
    let state = || fs::read_to_string(home.join("agy")).unwrap_or_default();
    let command = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let mut log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(home.join("agy.log"))
        .unwrap();
    writeln!(log, "{command}").unwrap();
    assert_eq!(
        std::env::var("AGY_CLI_DISABLE_AUTO_UPDATE").unwrap(),
        "true"
    );
    let refuse = |text: &str| {
        eprintln!("Error: {text}");
        std::process::exit(1);
    };
    match (command.as_str(), state().trim()) {
        ("--version", "old") => println!("1.4.0"),
        ("--version", _) => println!("1.6.3"),
        ("usage --json", "signed-out") => refuse("SECRET please sign in"),
        ("usage --json", "offline") => refuse("SECRET no network"),
        ("usage --json", "slow") => thread::sleep(Duration::from_secs(20)),
        ("usage --json", "garbage") => println!("not json"),
        ("usage --json", _) => println!(
            r#"{{"status":"SUCCESS","command":{{"name":"usage","data":{{"groups":[{{"name":"Gemini Models","buckets":[{{"id":"gemini-5h","window":"5h","remaining_fraction":0.62,"reset_time":"2090-01-01T00:00:00Z"}}]}}]}}}}}}"#
        ),
        ("login --status", "signed-out") => refuse("not signed in"),
        ("login --status", _) => {}
        ("login", _) => {
            while !home.join("browser").exists() {
                thread::sleep(Duration::from_millis(20));
            }
            fs::write(home.join("agy"), "").unwrap();
        }
        _ => panic!("the client sent a command outside its allow list"),
    }
}
