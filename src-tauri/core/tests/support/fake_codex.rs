//! Stand-in for `codex app-server`. The scenario is chosen by a `scenario` file in the
//! `CODEX_HOME` directory, and every received method is appended to `requests.log` there.

use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

fn main() {
    let home = PathBuf::from(std::env::var_os("CODEX_HOME").unwrap());
    let text = |name: &str| fs::read_to_string(home.join(name)).unwrap_or_default();
    let log = |line: &str| {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(home.join("requests.log"))
            .unwrap();
        writeln!(file, "{line}").unwrap();
    };
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    log(&format!(
        "start {} pid={}",
        arguments.join(" "),
        std::process::id()
    ));
    if text("scenario").trim() == "crash" {
        std::process::exit(3);
    }

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let message: Value = serde_json::from_str(&line).unwrap();
        let scenario = text("scenario");
        let scenario = scenario.trim();
        let Some(method) = message["method"].as_str() else {
            log(&format!("answer {}", message["error"]["code"]));
            continue;
        };
        log(method);
        let id = &message["id"];
        match method {
            "initialize" => {
                assert_eq!(message["params"]["clientInfo"]["name"], "limitloom");
                send(&json!({ "id": id, "result": { "userAgent": "fake" } }));
                send(&json!({ "method": "remoteControl/status/changed", "params": {} }));
            }
            "initialized" => {
                send(&json!({ "id": "server-1", "method": "item/tool/call", "params": {} }));
            }
            "account/read" => {
                assert_eq!(message["params"]["refreshToken"], false);
                let account = match scenario {
                    "signed-out" => Value::Null,
                    "api-key" => json!({ "type": "apiKey" }),
                    _ => {
                        json!({ "type": "chatgpt", "email": "SECRET@example.invalid", "planType": "plus" })
                    }
                };
                send(
                    &json!({ "id": id, "result": { "account": account, "requiresOpenaiAuth": true } }),
                );
            }
            "account/rateLimits/read" => match scenario {
                "offline" => {
                    send(&json!({ "id": id, "error": { "code": -32603, "message": "SECRET" } }))
                }
                "old-version" => {
                    send(&json!({ "id": id, "error": { "code": -32601, "message": "?" } }))
                }
                "garbage" => println!("not json"),
                "silent" => {}
                "huge" => println!("{}", "x".repeat(2 * 1024 * 1024)),
                "slow" => {
                    thread::sleep(Duration::from_millis(400));
                    send(&json!({ "id": id, "result": limits(&text("limits.json")) }));
                }
                _ => send(&json!({ "id": id, "result": limits(&text("limits.json")) })),
            },
            _ => panic!("the client sent a method outside its allow list"),
        }
    }
    log("end");
}

fn limits(custom: &str) -> Value {
    serde_json::from_str(custom).unwrap_or_else(|_| {
        json!({
            "rateLimits": { "limitId": "codex" },
            "rateLimitsByLimitId": { "codex": {
                "limitId": "codex",
                "planType": "plus",
                "primary": { "usedPercent": 24, "windowDurationMins": 300, "resetsAt": 4_000_000_000_i64 },
                "secondary": { "usedPercent": 36, "windowDurationMins": 10_080, "resetsAt": 4_000_100_000_i64 }
            }}
        })
    })
}

fn send(message: &Value) {
    println!("{message}");
    io::stdout().flush().unwrap();
}
