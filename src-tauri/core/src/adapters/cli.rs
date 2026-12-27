//! Official command line tools that answer one question per start. The tool keeps the
//! credentials. This app only starts it and reads what it prints.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::{ChildStdout, Command, ExitStatus};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::process::{Descendants, OwnedProcess};
use crate::application::contract::IssueCode;
use crate::application::ports::{
    EventSink, SignIn, SignInEvent, SignInSink, Source, SourceEvent, SourceFailure,
};

/// Shorter than the engine's own limit, so the process is gone before a retry.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
const TIME_FOR_THE_USER: Duration = Duration::from_secs(10 * 60);
const POLL: Duration = Duration::from_millis(50);
const MAX_OUTPUT_BYTES: u64 = 1024 * 1024;

pub struct Cli {
    executable: PathBuf,
    directory: PathBuf,
    environment: &'static [(&'static str, &'static str)],
    /// Variables of the app's own environment that the tool must not see.
    hidden: &'static [&'static str],
}

pub struct Answer {
    pub status: ExitStatus,
    pub output: Vec<u8>,
}

pub enum Interrupted {
    Stopped,
    Failed(SourceFailure),
}

impl Interrupted {
    pub fn fatal(code: IssueCode) -> Self {
        Self::Failed(SourceFailure::fatal(code))
    }

    /// The tool works, but its provider did not answer. The next reading may succeed.
    pub fn unavailable() -> Self {
        Self::Failed(SourceFailure {
            code: IssueCode::ProviderUnavailable,
            retry_after: None,
            alive: true,
        })
    }
}

pub type Reading = Result<SourceEvent, Interrupted>;

/// Starts the tool during a reading.
pub struct Session<'a> {
    cli: &'a Cli,
    inbox: &'a Receiver<Input>,
}

impl Session<'_> {
    pub fn ask(&self, arguments: &[&str]) -> Result<Answer, Interrupted> {
        self.run(arguments, None)
    }

    pub fn ask_with_input(&self, arguments: &[&str], input: &str) -> Result<Answer, Interrupted> {
        self.run(arguments, Some(input))
    }

    fn run(&self, arguments: &[&str], input: Option<&str>) -> Result<Answer, Interrupted> {
        let owned = Descendants::EndWithApp;
        self.cli
            .run(arguments, input, owned, ANSWER_TIMEOUT, self.inbox)
    }
}

pub enum Input {
    Read,
    Stop,
}

struct Worker {
    queue: Sender<Input>,
    worker: JoinHandle<()>,
}

impl Worker {
    fn start(
        name: &str,
        run: impl FnOnce(&Receiver<Input>) + Send + 'static,
    ) -> Result<Box<Self>, SourceFailure> {
        let (queue, inbox) = mpsc::channel();
        let worker = thread::Builder::new()
            .name(name.into())
            .spawn(move || run(&inbox))
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Box::new(Self { queue, worker }))
    }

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

impl Cli {
    /// `directory` is an empty one of our own: no project configuration is picked up.
    pub fn new(
        executable: Option<PathBuf>,
        directory: PathBuf,
        environment: &'static [(&'static str, &'static str)],
        hidden: &'static [&'static str],
    ) -> Result<Self, SourceFailure> {
        let executable = executable.ok_or(SourceFailure::fatal(IssueCode::CliNotFound))?;
        std::fs::create_dir_all(&directory)
            .map_err(|_| SourceFailure::fatal(IssueCode::CliStartFailed))?;
        Ok(Self {
            executable,
            directory,
            environment,
            hidden,
        })
    }

    /// Calls `read` for every requested reading until the source is stopped.
    pub fn into_source(
        self,
        name: &str,
        events: EventSink,
        mut read: impl FnMut(&Session) -> Reading + Send + 'static,
    ) -> Result<Box<dyn Source>, SourceFailure> {
        let worker = Worker::start(name, move |inbox| {
            while let Ok(Input::Read) = inbox.recv() {
                match read(&Session { cli: &self, inbox }) {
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
        })?;
        Ok(worker)
    }

    /// The tool opens the browser itself and ends once the user is done.
    pub fn into_sign_in(
        self,
        name: &str,
        arguments: &'static [&'static str],
        events: SignInSink,
    ) -> Result<Box<dyn SignIn>, SourceFailure> {
        let worker = Worker::start(name, move |inbox| {
            let browser_stays = Descendants::Independent;
            let success = match self.run(arguments, None, browser_stays, TIME_FOR_THE_USER, inbox) {
                Err(Interrupted::Stopped) => return,
                Err(Interrupted::Failed(_)) => false,
                Ok(answer) => answer.status.success(),
            };
            events(SignInEvent::Finished { success });
        })?;
        Ok(worker)
    }

    /// Runs one command to its end. A stop request ends the process right away.
    fn run(
        &self,
        arguments: &[&str],
        input: Option<&str>,
        descendants: Descendants,
        limit: Duration,
        inbox: &Receiver<Input>,
    ) -> Result<Answer, Interrupted> {
        let failed = |_: io::Error| Interrupted::fatal(IssueCode::CliStartFailed);
        let mut command = Command::new(&self.executable);
        command
            .args(arguments)
            .envs(self.environment.iter().copied());
        for variable in self.hidden {
            command.env_remove(variable);
        }
        let mut process =
            OwnedProcess::spawn(command, &self.directory, descendants).map_err(failed)?;
        let reader = process.child().stdout.take().map(collect);
        if let Some(input) = input
            && let Some(mut stdin) = process.child().stdin.take()
        {
            // A tool that ended early explains itself with its exit code.
            let _ = stdin.write_all(input.as_bytes());
        }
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
        // A browser started by the tool may keep the pipe open, so this does not wait long.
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
