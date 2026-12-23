use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;

use claude_bridge::{
    APP_IDENTIFIER, Bridge, BridgeConfig, LineTemplates, SCHEMA_VERSION, StoreOutcome, read_reading,
};
use jiff::{SignedDuration, Timestamp};

const HELPER: &str = env!("CARGO_BIN_EXE_limitloom-claude-bridge");
const PAYLOAD: &str = r#"{"session_id":"MUST_NOT_SURVIVE","cwd":"C:\\Gizli Proje","rate_limits":{
  "five_hour":{"used_percentage":88,"resets_at":1893458160},
  "seven_day":{"used_percentage":58,"resets_at":1893888000}},"unrelated":"MUST_NOT_SURVIVE"}"#;

struct Profile {
    local: PathBuf,
    bridge: Bridge,
}

impl Profile {
    fn new(name: &str) -> Self {
        let local = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("Çağrı Kaya {name}"))
            .join("AppData/Local");
        let _ = fs::remove_dir_all(&local);
        fs::create_dir_all(&local).unwrap();
        let bridge = Bridge::in_app_data(&local.join(APP_IDENTIFIER));
        Self { local, bridge }
    }

    fn enable(&self, generation: u64) {
        self.bridge.configure(&config(generation, true)).unwrap();
    }

    fn run(&self, args: &[&str], input: &str) -> Output {
        let mut command = Command::new(HELPER);
        command.args(args);
        self.feed(command, input)
    }

    fn feed(&self, mut command: Command, input: &str) -> Output {
        let mut child = command
            .env("LOCALAPPDATA", &self.local)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        child.wait_with_output().unwrap()
    }

    fn stored_files(&self) -> String {
        fs::read_dir(self.bridge.directory())
            .map(|entries| {
                entries
                    .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn config(generation: u64, enabled: bool) -> BridgeConfig {
    BridgeConfig {
        schema_version: SCHEMA_VERSION,
        generation,
        enabled,
        line: LineTemplates {
            five_hour: "5 sa %{value} kaldı".into(),
            seven_day: "7 g %{value} kaldı".into(),
        },
    }
}

fn payload(used: f64) -> String {
    format!(
        r#"{{"rate_limits":{{"five_hour":{{"used_percentage":{used},"resets_at":1893458160}}}}}}"#
    )
}

#[test]
fn standalone_mode_prints_a_line_and_stores_only_allowed_fields() {
    let profile = Profile::new("standalone");
    profile.enable(3);
    let output = profile.run(&[], PAYLOAD);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        "5 sa %12 kaldı · 7 g %42 kaldı"
    );
    let observation = profile.bridge.observation(3).unwrap();
    assert_eq!(observation.five_hour.unwrap().used_percent, Some(88.0));
    let stored = profile.stored_files();
    assert!(!stored.contains("MUST_NOT_SURVIVE") && !stored.contains("Gizli"));
}

#[test]
fn quiet_mode_and_bad_input_stay_silent_and_successful() {
    let profile = Profile::new("quiet");
    profile.enable(1);
    let huge = "x".repeat(400_000);
    for (args, input) in [
        (&["--quiet"][..], PAYLOAD),
        (&[][..], "{broken"),
        (&[][..], "{}"),
        (&[][..], huge.as_str()),
    ] {
        let output = profile.run(args, input);
        assert!(output.status.success());
        assert!(output.stdout.is_empty() && output.stderr.is_empty());
    }
    assert!(profile.bridge.observation(1).is_some());
}

#[test]
fn disabled_or_unconfigured_helper_records_nothing() {
    let profile = Profile::new("disabled");
    assert!(profile.run(&[], PAYLOAD).stdout.is_empty());
    assert!(!profile.bridge.directory().exists());

    profile.enable(1);
    profile.run(&["--quiet"], PAYLOAD);
    profile.bridge.configure(&config(2, false)).unwrap();
    assert!(profile.run(&[], PAYLOAD).stdout.is_empty());
    assert!(profile.bridge.observation(1).is_none());
    assert!(profile.bridge.observation(2).is_none());
}

#[test]
fn repeated_content_keeps_its_first_observation_time() {
    let profile = Profile::new("repeat");
    profile.enable(1);
    let start = Timestamp::now();
    let read = |used| read_reading(payload(used).as_bytes()).unwrap();
    let later = start + SignedDuration::from_mins(9);
    let record = |used, at| profile.bridge.record(read(used), at).unwrap();

    assert_eq!(record(24.0, start), StoreOutcome::Stored);
    assert_eq!(record(24.0, later), StoreOutcome::Unchanged);
    assert_eq!(profile.bridge.observation(1).unwrap().observed_at, start);
    assert_eq!(record(31.0, later), StoreOutcome::Stored);
    assert_eq!(record(20.0, start), StoreOutcome::Superseded);
}

#[test]
fn interrupted_write_is_ignored_and_replaced() {
    let profile = Profile::new("interrupted");
    profile.enable(1);
    let directory = profile.bridge.directory();
    fs::write(directory.join("observation.json.tmp"), "{\"schemaVer").unwrap();
    fs::write(directory.join("observation.json"), "{\"schemaVer").unwrap();
    assert!(profile.bridge.observation(1).is_none());
    profile.run(&["--quiet"], PAYLOAD);
    assert!(profile.bridge.observation(1).is_some());
}

#[test]
fn concurrent_helpers_always_leave_a_complete_record() {
    let profile = Profile::new("concurrent");
    profile.enable(1);
    thread::scope(|scope| {
        for used in 0..12 {
            let profile = &profile;
            scope.spawn(move || {
                assert!(
                    profile
                        .run(&["--quiet"], &payload(f64::from(used)))
                        .status
                        .success()
                );
            });
        }
    });
    assert!(profile.bridge.observation(1).is_some());
    assert!(
        !profile
            .bridge
            .directory()
            .join("observation.json.tmp")
            .exists()
    );
}

#[cfg(windows)]
#[test]
fn redirected_directory_is_never_written() {
    let profile = Profile::new("redirected");
    let elsewhere = profile.local.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(
        elsewhere.join("bridge.json"),
        serde_json::to_vec(&config(1, true)).unwrap(),
    )
    .unwrap();
    fs::create_dir_all(profile.bridge.directory().parent().unwrap()).unwrap();
    let linked = Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(profile.bridge.directory())
        .arg(elsewhere.as_os_str().to_string_lossy().replace('/', "\\"))
        .output()
        .unwrap();
    assert!(linked.status.success());
    profile.run(&["--quiet"], PAYLOAD);
    assert!(!elsewhere.join("observation.json").exists());
}

/// Runs the texts that the app offers for copying inside real shells.
#[cfg(windows)]
mod shells {
    use super::*;
    use claude_bridge::integration;

    fn installed_helper(profile: &Profile) -> PathBuf {
        let directory = profile.local.join("Program's $HOME");
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("limitloom-claude-bridge.exe");
        fs::copy(HELPER, &path).unwrap();
        path
    }

    fn git_bash() -> Option<PathBuf> {
        let program_files = PathBuf::from(std::env::var_os("ProgramFiles")?);
        Some(program_files.join("Git/bin/bash.exe")).filter(|path| path.is_file())
    }

    fn powershell(arguments: &[&str]) -> Command {
        let mut command = Command::new("powershell");
        command
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass"])
            .args(arguments);
        command
    }

    #[test]
    fn git_bash_script_keeps_its_output_and_exit_code() {
        let Some(bash) = git_bash() else {
            eprintln!("skipped: Git Bash is not installed");
            return;
        };
        let profile = Profile::new("bash");
        profile.enable(1);
        let helper = installed_helper(&profile);
        let line = integration::bash_script_line(&helper);
        let script = profile.local.join("satır.sh");
        let text = format!("input=$(cat)\n{line}\necho \"özgün ${{#input}}\"\nexit 7\n");
        fs::write(&script, text).unwrap();
        let mut command = Command::new(&bash);
        command.arg(&script);
        let output = profile.feed(command, PAYLOAD);
        assert_eq!(output.status.code(), Some(7));
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.starts_with("özgün ") && text.lines().count() == 1);
        assert!(profile.bridge.observation(1).is_some());

        let mut command = Command::new(&bash);
        command.args(["-c", &integration::bash_command(&helper)]);
        let output = profile.feed(command, PAYLOAD);
        assert!(String::from_utf8_lossy(&output.stdout).contains("%12"));
    }

    #[test]
    fn powershell_script_keeps_its_output_and_exit_code() {
        let profile = Profile::new("powershell");
        profile.enable(1);
        let helper = installed_helper(&profile);
        let line = integration::powershell_script_line(&helper);
        let script = profile.local.join("satır.ps1");
        let text = format!(
            "\u{feff}$payload = [Console]::In.ReadToEnd()\ncmd /c exit 7\n{line}\nWrite-Output \"original $($payload.Length)\"\nexit $LASTEXITCODE\n"
        );
        fs::write(&script, text).unwrap();
        let output = profile.feed(powershell(&["-File", &script.to_string_lossy()]), PAYLOAD);
        assert_eq!(output.status.code(), Some(7));
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(text.starts_with("original ") && text.lines().count() == 1);
        assert!(profile.bridge.observation(1).is_some());

        let command = integration::powershell_command(&helper);
        let output = profile.feed(powershell(&["-Command", &command]), PAYLOAD);
        assert!(String::from_utf8_lossy(&output.stdout).contains("%12"));
    }

    #[test]
    fn plain_paths_share_one_command_in_both_shells() {
        let profile = Profile::new("shared");
        profile.enable(1);
        let root = std::env::temp_dir().join(format!("limitloom-Çağrı-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let helper = root.join("bridge.exe");
        fs::copy(HELPER, &helper).unwrap();
        // Short names such as RUNNER~1 on build machines legitimately need quotes.
        if let Some(shared) = integration::shared_command(&helper) {
            let mut commands = vec![powershell(&["-Command", &shared])];
            if let Some(bash) = git_bash() {
                let mut command = Command::new(bash);
                command.args(["-c", &shared]);
                commands.push(command);
            }
            for command in commands {
                let output = profile.feed(command, PAYLOAD);
                assert!(String::from_utf8_lossy(&output.stdout).contains("%12"));
            }
        }
        fs::remove_dir_all(root).unwrap();
        let spaced = Path::new(r"C:\Çağrı Kaya\bridge.exe");
        assert_eq!(integration::shared_command(spaced), None);
    }
}
