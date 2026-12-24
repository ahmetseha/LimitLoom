//! Gemini limits through Google's Antigravity CLI (`agy`). Checked signed out against
//! version 1.6.3. The CLI keeps the credentials and answers `usage --json`.

mod usage;

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{ChildStdout, Command, ExitStatus};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use jiff::Timestamp;

use super::process::{Descendants, OwnedProcess};
use crate::application::contract::{ConnectionMethod, IssueCode, ProviderDescriptor, SourceKind};
use crate::application::ports::{
    EventSink, Provider, SignIn, SignInEvent, SignInSink, Source, SourceContext, SourceEvent,
    SourceFailure,
};

pub const ID: &str = "antigravity";

const EXECUTABLE: &str = "agy.exe";
/// The first version with `usage --json`.
const OLDEST_VERSION: [u32; 3] = [1, 5, 22];
/// Shorter than the engine's own limit, so the process is gone before a retry.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const TIME_FOR_THE_USER: Duration = Duration::from_secs(10 * 60);
const POLL: Duration = Duration::from_millis(50);
const MAX_OUTPUT_BYTES: u64 = 1024 * 1024;

pub struct AntigravityProvider {
    directories: Vec<PathBuf>,
    working_directory: PathBuf,
}

impl AntigravityProvider {
    pub fn for_current_user(app_data: &Path) -> Self {
        let installed =
            std::env::var_os("LOCALAPPDATA").map(|root| PathBuf::from(root).join("agy/bin"));
        let path = std::env::var_os("PATH").unwrap_or_default();
        let current = std::env::current_dir().ok();
        let directories = installed
            .into_iter()
            .chain(std::env::split_paths(&path))
            .filter(|directory| Some(directory) != current.as_ref());
        Self::new(directories, app_data)
    }

    pub fn new(directories: impl IntoIterator<Item = PathBuf>, app_data: &Path) -> Self {
        Self {
            directories: directories
                .into_iter()
                .filter(|directory| directory.is_absolute())
                .collect(),
            working_directory: app_data.join("antigravity-session"),
        }
    }

    fn find(&self) -> Option<PathBuf> {
        self.directories
            .iter()
            .map(|directory| directory.join(EXECUTABLE))
            .find(|file| file.is_file())
    }

    fn cli(&self) -> Result<Cli, SourceFailure> {
        let executable = self
            .find()
            .ok_or(SourceFailure::fatal(IssueCode::CliNotFound))?;
        // An empty directory of our own: no project configuration is picked up.
        std::fs::create_dir_all(&self.working_directory)
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Cli {
            executable,
            directory: self.working_directory.clone(),
        })
    }
}

impl Provider for AntigravityProvider {
    fn descriptor(&self) -> ProviderDescriptor {
        ProviderDescriptor {
            id: ID.into(),
            kind: SourceKind::Pull,
            method: ConnectionMethod::LocalCli,
            can_sign_in: true,
            main_bucket_id: Some(usage::MAIN_BUCKET.into()),
            slow: true,
        }
    }

    fn is_installed(&self) -> bool {
        self.find().is_some()
    }

    fn connect(&self, context: SourceContext) -> Result<Box<dyn Source>, SourceFailure> {
        let cli = self.cli()?;
        let (queue, inbox) = mpsc::channel();
        let events = context.events;
        let worker = thread::Builder::new()
            .name("antigravity-client".into())
            .spawn(move || run_source(&cli, &inbox, &events))
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Box::new(Worker { queue, worker }))
    }

    fn sign_in(&self, events: SignInSink) -> Result<Box<dyn SignIn>, SourceFailure> {
        let cli = self.cli()?;
        let (queue, inbox) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("antigravity-login".into())
            .spawn(move || {
                // The CLI opens the browser itself and ends once the user is done.
                let result = cli.run(
                    &["login"],
                    Descendants::Independent,
                    TIME_FOR_THE_USER,
                    &inbox,
                );
                let success = match result {
                    Err(Interrupted::Stopped) => return,
                    Err(_) => false,
                    Ok(answer) => answer.status.success(),
                };
                events(SignInEvent::Finished { success });
            })
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Box::new(Worker { queue, worker }))
    }
}

enum Input {
    Read,
    Stop,
}

struct Worker {
    queue: Sender<Input>,
    worker: JoinHandle<()>,
}

impl Worker {
    fn end(self) -> Option<JoinHandle<()>> {
        let _ = self.queue.send(Input::Stop);
        Some(self.worker)
    }
}

impl Source for Worker {
    fn request_reading(&self) {
        let _ = self.queue.send(Input::Read);
    }

    fn stop(self: Box<Self>) -> Option<JoinHandle<()>> {
        self.end()
    }
}

impl SignIn for Worker {
    fn stop(self: Box<Self>) -> Option<JoinHandle<()>> {
        self.end()
    }
}

enum Interrupted {
    Stopped,
    Failed(SourceFailure),
}

impl Interrupted {
    fn fatal(code: IssueCode) -> Self {
        Self::Failed(SourceFailure::fatal(code))
    }
}

fn run_source(cli: &Cli, inbox: &Receiver<Input>, events: &EventSink) {
    let mut version_checked = false;
    while let Ok(Input::Read) = inbox.recv() {
        match read(cli, inbox, &mut version_checked) {
            Ok(event) => events(event),
            Err(Interrupted::Stopped) => return,
            Err(Interrupted::Failed(failure)) => {
                let alive = failure.alive;
                events(SourceEvent::Failed(failure));
                if !alive {
                    return;
                }
            }
        }
    }
}

fn read(
    cli: &Cli,
    inbox: &Receiver<Input>,
    version_checked: &mut bool,
) -> Result<SourceEvent, Interrupted> {
    let ask =
        |arguments: &[&str]| cli.run(arguments, Descendants::EndWithApp, ANSWER_TIMEOUT, inbox);
    if !*version_checked {
        let answer = ask(&["--version"])?;
        if !answer.status.success() || !is_supported(&answer.output) {
            return Err(Interrupted::fatal(IssueCode::CliIncompatible));
        }
        *version_checked = true;
    }
    let answer = ask(&["usage", "--json"])?;
    if answer.status.success() {
        return usage::parse(&answer.output, Timestamp::now())
            .map(SourceEvent::Reading)
            .ok_or(Interrupted::fatal(IssueCode::InvalidResponse));
    }
    // The exit code does not say why. The status command does, without parsing prose.
    let signed_in = ask(&["login", "--status"])?.status.success();
    Err(if signed_in {
        Interrupted::Failed(SourceFailure {
            code: IssueCode::ProviderUnavailable,
            retry_after: None,
            alive: true,
        })
    } else {
        Interrupted::fatal(IssueCode::SignInRequired)
    })
}

fn is_supported(output: &[u8]) -> bool {
    let text = String::from_utf8_lossy(output);
    let parts: Option<Vec<u32>> = text
        .trim()
        .split('.')
        .map(|part| part.parse().ok())
        .collect();
    parts.is_some_and(|version| version.len() == 3 && version[..] >= OLDEST_VERSION[..])
}

struct Cli {
    executable: PathBuf,
    directory: PathBuf,
}

struct Answer {
    status: ExitStatus,
    output: Vec<u8>,
}

impl Cli {
    /// Runs one command to its end. A stop request ends the process right away.
    fn run(
        &self,
        arguments: &[&str],
        descendants: Descendants,
        limit: Duration,
        inbox: &Receiver<Input>,
    ) -> Result<Answer, Interrupted> {
        let failed = |_: io::Error| Interrupted::fatal(IssueCode::CliStartFailed);
        let mut command = Command::new(&self.executable);
        command
            .args(arguments)
            .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true");
        let mut process =
            OwnedProcess::spawn(command, &self.directory, descendants).map_err(failed)?;
        let reader = process.child().stdout.take().map(collect);
        let deadline = Instant::now() + limit;
        let status = loop {
            match process.child().try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {}
                _ => {
                    process.stop();
                    return Err(Interrupted::fatal(IssueCode::Timeout));
                }
            }
            match inbox.recv_timeout(POLL) {
                Ok(Input::Read) | Err(RecvTimeoutError::Timeout) => {}
                Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => {
                    process.stop();
                    return Err(Interrupted::Stopped);
                }
            }
        };
        // A browser started by the CLI may keep the pipe open, so this does not wait long.
        let output = reader.and_then(|output| output.recv_timeout(Duration::from_secs(1)).ok());
        Ok(Answer {
            status,
            output: output.unwrap_or_default(),
        })
    }
}

fn collect(stdout: ChildStdout) -> Receiver<Vec<u8>> {
    let (result, output) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stdout.take(MAX_OUTPUT_BYTES).read_to_end(&mut bytes);
        let _ = result.send(bytes);
    });
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_compared_as_numbers() {
        for (version, expected) in [
            ("1.5.22\r\n", true),
            ("1.6.3", true),
            ("1.10.0", true),
            ("2.0.0", true),
            ("1.5.9", false),
            ("agy version ?", false),
            ("", false),
        ] {
            assert_eq!(is_supported(version.as_bytes()), expected, "{version}");
        }
    }
}
