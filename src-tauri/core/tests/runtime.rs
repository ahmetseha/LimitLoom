//! The complete core with real threads, a real database and a fake provider process.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use limitloom_core::adapters::antigravity::AntigravityProvider;
use limitloom_core::adapters::claude::ClaudeProvider;
use limitloom_core::adapters::clock::SystemClock;
use limitloom_core::adapters::codex::{CodexProvider, Discovery};
use limitloom_core::adapters::storage::SqliteStorage;
use limitloom_core::application::contract::*;
use limitloom_core::application::ports::*;
use limitloom_core::application::runtime::{Runtime, Setup};
use limitloom_core::domain::preferences::{Preferences, ThemePreference};

struct SilentHost(Arc<Mutex<Vec<ViewState>>>);

impl Host for SilentHost {
    fn publish(&self, state: &ViewState) {
        self.0.lock().unwrap().push(state.clone());
    }
    fn notify(&self, _: &[AlertItem], _: Language) {}
    fn open_browser(&self, url: &str) -> bool {
        fs::write(home().join("opened"), url).is_ok()
    }
}

struct App {
    root: PathBuf,
    runtime: Runtime,
    published: Arc<Mutex<Vec<ViewState>>>,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("CODEX_HOME").expect("set by run_scenario"))
}

fn launch(root: &Path) -> App {
    let binaries = root.join("bin klasörü");
    fs::create_dir_all(&binaries).unwrap();
    let executable = binaries.join("codex.exe");
    if !executable.exists() {
        fs::copy(env!("CARGO_BIN_EXE_fake-codex"), &executable).unwrap();
    }
    fs::copy(env!("CARGO_BIN_EXE_fake-agy"), binaries.join("agy.exe")).unwrap();
    fs::copy(
        env!("CARGO_BIN_EXE_fake-claude"),
        binaries.join("claude.exe"),
    )
    .unwrap();
    let data = root.join("data");
    let published = Arc::new(Mutex::new(Vec::new()));
    let runtime = Runtime::start(Setup {
        providers: vec![
            Arc::new(AntigravityProvider::new([binaries.clone()], &data)),
            Arc::new(CodexProvider::new(
                Discovery::new([binaries.clone()]),
                &data,
            )),
            Arc::new(ClaudeProvider::new(
                [binaries],
                &data,
                Some(root.join("user/.claude")),
            )),
        ],
        storage: SqliteStorage::open(&data).map(|storage| Box::new(storage) as Box<dyn Storage>),
        clock: Arc::new(SystemClock::default()),
        host: Box::new(SilentHost(published.clone())),
        system_locale: "de-AT".into(),
    });
    App {
        root: root.to_owned(),
        runtime,
        published,
    }
}

impl App {
    fn provider(&self, id: &str) -> ProviderView {
        let state = self.runtime.state();
        let mut providers = state.providers.into_iter();
        providers.find(|p| p.descriptor.id == id).unwrap()
    }

    fn wait(&self, id: &str, what: impl Fn(&ProviderView) -> bool) -> ProviderView {
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            let provider = self.provider(id);
            if what(&provider) {
                return provider;
            }
            assert!(Instant::now() < deadline, "still {provider:?}");
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn enable(&self, id: &'static str, enabled: bool) {
        self.runtime
            .call(move |app| app.set_connection_enabled(id, enabled))
            .unwrap();
    }

    fn sign_in(&self, id: &'static str) {
        self.runtime.call(move |app| app.sign_in(id)).unwrap();
    }

    fn close(self) -> PathBuf {
        self.runtime.shutdown();
        self.root
    }
}

fn root() -> PathBuf {
    home().parent().unwrap().to_owned()
}

fn requests() -> String {
    fs::read_to_string(home().join("requests.log")).unwrap_or_default()
}

/// The fake reads `CODEX_HOME`, which is process wide. Each scenario therefore runs in
/// its own process: this binary starts itself with a filter for one ignored test.
fn run_scenario(name: &str, scenario: &str) {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("runtime {name}"));
    let _ = fs::remove_dir_all(&root);
    let home = root.join("home");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("scenario"), scenario).unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", &format!("inner::{name}")])
        .env("CODEX_HOME", &home)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 passed"), "{text}");
}

macro_rules! scenarios {
    ($($name:ident: $scenario:literal,)+) => {
        $(#[test] fn $name() { run_scenario(stringify!($name), $scenario); })+
    };
}

scenarios! {
    connects_reads_and_leaves_no_process_behind: "",
    every_failure_has_a_safe_code: "",
    late_answer_after_disconnect_is_ignored: "slow",
    claude_reads_and_signs_in: "",
    claude_failures_have_safe_codes: "",
    settings_survive_and_clearing_is_complete: "",
    damaged_storage_is_read_only_until_confirmed: "",
    codex_sign_in_ends_with_a_reading: "signed-out",
    codex_sign_in_can_fail_or_be_cancelled: "signed-out",
    antigravity_reads_and_signs_in: "",
    antigravity_failures_have_safe_codes: "",
}

fn eventually(what: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    while !what() {
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(10));
    }
}

mod inner {
    use super::*;

    #[test]
    #[ignore = "started by its scenario"]
    fn connects_reads_and_leaves_no_process_behind() {
        let app = launch(&root());
        thread::sleep(Duration::from_millis(100));
        assert_eq!(requests(), "", "no process without consent");
        app.enable("codex", true);
        let provider = app.wait("codex", |p| !p.buckets.is_empty());
        assert_eq!(provider.status, ConnectionStatus::Ready);
        assert_eq!(provider.buckets[0].plan.as_deref(), Some("Plus"));
        assert_eq!(provider.buckets[0].windows[0].remaining_percent, Some(76.0));
        let published = serde_json::to_string(&*app.published.lock().unwrap()).unwrap();
        assert!(!published.contains("SECRET"));

        for round in 0..3 {
            app.enable("codex", false);
            app.enable("codex", true);
            app.wait("codex", |p| !p.buckets.is_empty());
            assert!(requests().matches("start app-server").count() >= round + 2);
        }
        app.close();
        let log = requests();
        assert_eq!(log.matches("start ").count(), log.matches("end").count());
        assert!(log.contains("answer -32601"), "server requests are refused");
        for line in log.lines().filter(|line| line.contains('/')) {
            assert!(["account/read", "account/rateLimits/read"].contains(&line));
        }
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn every_failure_has_a_safe_code() {
        let app = launch(&root());
        let cases = [
            (
                "crash",
                IssueCode::CliIncompatible,
                ConnectionStatus::Unsupported,
            ),
            (
                "signed-out",
                IssueCode::SignInRequired,
                ConnectionStatus::NeedsSignIn,
            ),
            (
                "api-key",
                IssueCode::UnsupportedAccount,
                ConnectionStatus::Unsupported,
            ),
            (
                "old-version",
                IssueCode::CliIncompatible,
                ConnectionStatus::Unsupported,
            ),
            (
                "offline",
                IssueCode::ProviderUnavailable,
                ConnectionStatus::Error,
            ),
            (
                "garbage",
                IssueCode::InvalidResponse,
                ConnectionStatus::Error,
            ),
            ("huge", IssueCode::ConnectionLost, ConnectionStatus::Error),
        ];
        for (scenario, code, status) in cases {
            fs::write(home().join("scenario"), scenario).unwrap();
            app.enable("codex", true);
            let provider = app.wait("codex", |p| p.issue.is_some());
            assert_eq!(provider.issue.unwrap().code, code, "{scenario}");
            assert_eq!(provider.status, status, "{scenario}");
            app.enable("codex", false);
        }
        fs::rename(
            app.root.join("bin klasörü/codex.exe"),
            app.root.join("moved.exe"),
        )
        .unwrap();
        app.enable("codex", true);
        app.wait("codex", |p| {
            p.status == ConnectionStatus::Missing && !p.installed
        });
        app.close();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn codex_sign_in_ends_with_a_reading() {
        let app = launch(&root());
        // One press: connecting continues with the sign-in.
        app.enable("codex", true);
        let provider = app.wait("codex", |p| p.operation == Operation::SigningIn);
        assert!(!provider.can_refresh);
        let again = app.runtime.call(|app| app.sign_in("codex"));
        assert_eq!(again, Err(AppErrorCode::NotAllowed));
        eventually(|| home().join("opened").exists());
        fs::write(home().join("browser"), "ok").unwrap();
        let provider = app.wait("codex", |p| !p.buckets.is_empty());
        assert_eq!(provider.status, ConnectionStatus::Ready);
        let published = serde_json::to_string(&*app.published.lock().unwrap()).unwrap();
        assert!(!published.contains("auth.openai.com"));
        app.close();
        let log = requests();
        assert_eq!(log.matches("start ").count(), log.matches("end").count());
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn codex_sign_in_can_fail_or_be_cancelled() {
        let app = launch(&root());
        app.enable("codex", true);
        eventually(|| home().join("opened").exists());
        app.runtime.post(|app| app.cancel_sign_in("codex"));
        let provider = app.wait("codex", |p| p.operation == Operation::Idle);
        assert_eq!(provider.issue.unwrap().code, IssueCode::SignInRequired);
        eventually(|| requests().contains("account/login/cancel"));

        fs::write(home().join("browser"), "no").unwrap();
        app.sign_in("codex");
        let provider = app.wait("codex", |p| p.operation == Operation::Idle);
        assert_eq!(provider.issue.unwrap().code, IssueCode::SignInFailed);
        assert_eq!(provider.status, ConnectionStatus::NeedsSignIn);

        fs::write(home().join("scenario"), "wrong-page").unwrap();
        fs::remove_file(home().join("opened")).unwrap();
        fs::remove_file(home().join("browser")).unwrap();
        app.sign_in("codex");
        let provider = app.wait("codex", |p| p.operation == Operation::Idle);
        assert_eq!(provider.issue.unwrap().code, IssueCode::SignInFailed);
        assert!(!home().join("opened").exists());

        // Only a press starts a sign-in. A restart of the app does not.
        fs::write(home().join("scenario"), "signed-out").unwrap();
        let app = launch(&app.close());
        app.wait("codex", |p| p.status == ConnectionStatus::NeedsSignIn);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(app.provider("codex").operation, Operation::Idle);

        // Quitting in the middle of a sign-in leaves nothing behind.
        app.sign_in("codex");
        eventually(|| home().join("opened").exists());
        app.close();
        let log = requests();
        assert_eq!(log.matches("start ").count(), log.matches("end").count());
    }

    fn agy(state: &str) {
        fs::write(home().join("agy"), state).unwrap();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn antigravity_reads_and_signs_in() {
        let app = launch(&root());
        agy("signed-out");
        app.enable("antigravity", true);
        app.wait("antigravity", |p| p.operation == Operation::SigningIn);
        fs::write(home().join("browser"), "ok").unwrap();
        let provider = app.wait("antigravity", |p| !p.buckets.is_empty());
        assert_eq!(provider.status, ConnectionStatus::Ready);
        assert_eq!(provider.buckets[0].windows[0].remaining_percent, Some(62.0));

        agy("slow");
        app.enable("antigravity", false);
        app.enable("antigravity", true);
        app.wait("antigravity", |p| p.operation == Operation::Loading);
        thread::sleep(Duration::from_millis(300));
        let started = Instant::now();
        app.close();
        assert!(started.elapsed() < Duration::from_secs(4));
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn antigravity_failures_have_safe_codes() {
        let app = launch(&root());
        for (state, code) in [
            ("old", IssueCode::CliIncompatible),
            ("signed-out", IssueCode::SignInRequired),
            ("offline", IssueCode::ProviderUnavailable),
            ("garbage", IssueCode::InvalidResponse),
        ] {
            agy(state);
            app.enable("antigravity", true);
            let provider = app.wait("antigravity", |p| p.issue.is_some());
            assert_eq!(provider.issue.unwrap().code, code, "{state}");
            app.enable("antigravity", false);
        }
        let published = serde_json::to_string(&*app.published.lock().unwrap()).unwrap();
        assert!(!published.contains("SECRET"));
        app.close();
    }

    fn claude(state: &str) {
        fs::write(home().join("claude"), state).unwrap();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn claude_reads_and_signs_in() {
        let app = launch(&root());
        // Left behind by an earlier build.
        let user = app.root.join("user/.claude");
        fs::create_dir_all(&user).unwrap();
        let settings = user.join("settings.json");
        fs::write(
            &settings,
            r#"{"statusLine":{"command":"C:/x/limitloom-claude-bridge.exe"}}"#,
        )
        .unwrap();
        assert!(!home().join("claude.log").exists(), "nothing runs unasked");

        claude("signed-out");
        app.enable("claude-code", true);
        app.wait("claude-code", |p| p.operation == Operation::SigningIn);
        assert_eq!(fs::read_to_string(&settings).unwrap(), "{}");
        fs::write(home().join("browser"), "ok").unwrap();
        let provider = app.wait("claude-code", |p| !p.buckets.is_empty());
        assert_eq!(provider.status, ConnectionStatus::Ready);
        assert_eq!(provider.buckets[0].plan.as_deref(), Some("Max"));
        let left: Vec<_> = provider.buckets[0]
            .windows
            .iter()
            .map(|window| window.remaining_percent.unwrap())
            .collect();
        assert_eq!(left, [77.0, 59.0]);
        app.close();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn claude_failures_have_safe_codes() {
        let app = launch(&root());
        for (state, code) in [
            ("old", IssueCode::CliIncompatible),
            ("signed-out", IssueCode::SignInRequired),
            ("api-key", IssueCode::UnsupportedAccount),
            ("offline", IssueCode::ProviderUnavailable),
            ("garbage", IssueCode::InvalidResponse),
        ] {
            claude(state);
            app.enable("claude-code", true);
            let provider = app.wait("claude-code", |p| p.issue.is_some());
            assert_eq!(provider.issue.unwrap().code, code, "{state}");
            app.enable("claude-code", false);
        }
        let published = serde_json::to_string(&*app.published.lock().unwrap()).unwrap();
        assert!(!published.contains("SECRET"));
        app.close();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn late_answer_after_disconnect_is_ignored() {
        let app = launch(&root());
        app.enable("codex", true);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !requests().contains("rateLimits") {
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(5));
        }
        app.enable("codex", false);
        thread::sleep(Duration::from_millis(700));
        assert!(app.provider("codex").buckets.is_empty());
        app.close();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn settings_survive_and_clearing_is_complete() {
        let root = root();
        let app = launch(&root);
        let light = Preferences {
            theme: ThemePreference::Light,
            ..Preferences::default()
        };
        let save = |app: &App, preferences: Preferences, version| {
            app.runtime
                .call(move |app| app.save_preferences(preferences, version))
        };
        save(&app, light.clone(), 0).unwrap();
        assert_eq!(save(&app, light.clone(), 0), Err(AppErrorCode::Conflict));
        let mut invalid = light.clone();
        invalid.thresholds.critical = 50.0;
        assert_eq!(save(&app, invalid, 1), Err(AppErrorCode::InvalidInput));
        app.enable("codex", true);
        app.wait("codex", |p| !p.buckets.is_empty());
        app.close();

        let app = launch(&root);
        let state = app.runtime.state();
        assert_eq!(state.preferences.theme, ThemePreference::Light);
        assert_eq!(state.locale.locale, "de-AT");
        app.wait("codex", |p| !p.buckets.is_empty());
        app.runtime.call(|app| app.clear_local_data()).unwrap();
        assert!(!app.provider("codex").enabled);
        app.close();

        let app = launch(&root);
        assert_eq!(app.runtime.state().preferences, Preferences::default());
        assert!(!app.provider("codex").enabled);
        app.close();
    }

    #[test]
    #[ignore = "started by its scenario"]
    fn damaged_storage_is_read_only_until_confirmed() {
        let root = root();
        fs::create_dir_all(root.join("data")).unwrap();
        fs::write(root.join("data/limitloom.db"), "broken ".repeat(50)).unwrap();
        let app = launch(&root);
        assert_eq!(app.runtime.state().storage, StorageHealth::Damaged);
        let refused = app
            .runtime
            .call(|app| app.set_connection_enabled("codex", true));
        assert_eq!(refused, Err(AppErrorCode::StorageUnavailable));
        let fresh = SqliteStorage::replace_unusable(&root.join("data")).unwrap();
        app.runtime
            .call(move |app| app.adopt_storage(Box::new(fresh)))
            .unwrap();
        assert_eq!(app.runtime.state().storage, StorageHealth::Ok);
        app.enable("codex", true);
        app.wait("codex", |p| !p.buckets.is_empty());
        app.close();
    }
}
