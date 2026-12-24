//! One worker owns the process and both pipes. Requests and output lines meet in one
//! queue, so responses and notifications are handled strictly in arrival order.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{ChildStdout, Command};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use jiff::Timestamp;
use serde_json::{Value, json};

use super::wire::{self, AccountKind, Incoming, method, notification};
use crate::adapters::process::{Descendants, OwnedProcess};
use crate::application::contract::IssueCode;
use crate::application::ports::{EventSink, Source, SourceEvent, SourceFailure};

const MAX_LINE_BYTES: usize = 1024 * 1024;

pub(super) enum Input {
    Line(Vec<u8>),
    /// End of output, a read error or a line beyond the limit.
    Closed,
    ReadLimits,
    Stop,
}

pub struct CodexSource {
    queue: Sender<Input>,
    worker: JoinHandle<()>,
}

pub fn start(
    executable: &Path,
    working_directory: &Path,
    events: EventSink,
) -> io::Result<CodexSource> {
    let (process, queue, inbox) = open(executable, working_directory)?;
    let worker = thread::Builder::new()
        .name("codex-client".into())
        .spawn(move || {
            let mut client = Client {
                process,
                events,
                next_id: 1,
                step: Step::Initializing(0),
                reading_wanted: false,
                account_id: None,
            };
            if let Err(failure) = client.run(&inbox) {
                (client.events)(SourceEvent::Failed(failure));
            }
            client.process.stop();
        })?;
    Ok(CodexSource { queue, worker })
}

/// Starts the server. Its output arrives in the returned queue.
pub(super) fn open(
    executable: &Path,
    working_directory: &Path,
) -> io::Result<(OwnedProcess, Sender<Input>, Receiver<Input>)> {
    let mut command = Command::new(executable);
    command.arg("app-server");
    let mut process = OwnedProcess::spawn(command, working_directory, Descendants::EndWithApp)?;
    let (queue, inbox) = mpsc::channel();
    if let Some(stdout) = process.child().stdout.take() {
        let lines = queue.clone();
        thread::Builder::new()
            .name("codex-output".into())
            .spawn(move || read_lines(stdout, &lines))?;
    }
    Ok((process, queue, inbox))
}

pub(super) fn write_message(process: &mut OwnedProcess, message: &Value) -> io::Result<()> {
    let mut line = message.to_string();
    line.push('\n');
    let stdin = process.child().stdin.as_mut();
    let stdin = stdin.ok_or(io::ErrorKind::BrokenPipe)?;
    stdin.write_all(line.as_bytes())?;
    stdin.flush()
}

impl Source for CodexSource {
    fn request_reading(&self) {
        let _ = self.queue.send(Input::ReadLimits);
    }

    fn stop(self: Box<Self>) -> Option<JoinHandle<()>> {
        let _ = self.queue.send(Input::Stop);
        Some(self.worker)
    }
}

fn read_lines(stdout: ChildStdout, lines: &Sender<Input>) {
    let mut reader = BufReader::new(stdout);
    loop {
        let mut line = Vec::new();
        let limit = MAX_LINE_BYTES as u64 + 1;
        let read = reader.by_ref().take(limit).read_until(b'\n', &mut line);
        let usable = matches!(read, Ok(count) if count > 0) && line.len() <= MAX_LINE_BYTES;
        let message = if usable {
            Input::Line(line)
        } else {
            Input::Closed
        };
        if lines.send(message).is_err() || !usable {
            return;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Initializing(u64),
    ReadingAccount(u64),
    Idle,
    ReadingLimits(u64),
}

struct Client {
    process: OwnedProcess,
    events: EventSink,
    next_id: u64,
    step: Step,
    reading_wanted: bool,
    account_id: Option<String>,
}

type Outcome<T = ()> = Result<T, SourceFailure>;

impl Client {
    /// Returns `Ok` when asked to stop.
    fn run(&mut self, inbox: &Receiver<Input>) -> Outcome {
        let id = self.take_id();
        self.step = Step::Initializing(id);
        self.send(&wire::initialize(id))?;
        loop {
            match inbox.recv() {
                Ok(Input::Line(line)) => self.receive(&line)?,
                Ok(Input::ReadLimits) => {
                    self.reading_wanted = true;
                    self.read_if_wanted()?;
                }
                Ok(Input::Closed) => {
                    let started = !matches!(self.step, Step::Initializing(_));
                    return Err(SourceFailure::fatal(if started {
                        IssueCode::ConnectionLost
                    } else {
                        IssueCode::CliIncompatible
                    }));
                }
                Ok(Input::Stop) | Err(_) => return Ok(()),
            }
        }
    }

    fn receive(&mut self, line: &[u8]) -> Outcome {
        if line.iter().all(u8::is_ascii_whitespace) {
            return Ok(());
        }
        let message: Incoming = serde_json::from_slice(line)
            .map_err(|_| SourceFailure::fatal(IssueCode::InvalidResponse))?;
        match (message.id, message.method) {
            (Some(id), Some(_)) => self.send(&wire::refusal(&id)),
            (None, Some(name)) => {
                self.notified(&name, &message.params);
                Ok(())
            }
            (Some(id), None) => {
                let answer = match (message.result, message.error) {
                    (_, Some(error)) => Err(error),
                    (result, None) => Ok(result.unwrap_or(Value::Null)),
                };
                self.answered(id.as_u64(), answer)
            }
            (None, None) => Ok(()),
        }
    }

    fn answered(&mut self, id: Option<u64>, answer: Result<Value, wire::RemoteError>) -> Outcome {
        match self.step {
            Step::Initializing(expected) if id == Some(expected) => {
                answer.map_err(|_| SourceFailure::fatal(IssueCode::CliIncompatible))?;
                self.send(&json!({ "method": method::INITIALIZED }))?;
                self.step = Step::Idle;
                self.read_if_wanted()
            }
            Step::ReadingAccount(expected) if id == Some(expected) => {
                let result = answer.map_err(|error| refused(&error))?;
                match wire::account_kind(&result) {
                    Some(AccountKind::Subscription) => {
                        let id = self.request(method::RATE_LIMITS_READ, Value::Null)?;
                        self.step = Step::ReadingLimits(id);
                        Ok(())
                    }
                    Some(AccountKind::SignedOut) => {
                        Err(SourceFailure::fatal(IssueCode::SignInRequired))
                    }
                    Some(AccountKind::Other) => {
                        Err(SourceFailure::fatal(IssueCode::UnsupportedAccount))
                    }
                    None => Err(SourceFailure::fatal(IssueCode::InvalidResponse)),
                }
            }
            Step::ReadingLimits(expected) if id == Some(expected) => {
                self.step = Step::Idle;
                let result = match answer {
                    Ok(result) => result,
                    Err(error) if error.is_unknown_method() => return Err(refused(&error)),
                    Err(_) => {
                        // The local server works. Its upstream request did not.
                        (self.events)(SourceEvent::Failed(SourceFailure {
                            code: IssueCode::ProviderUnavailable,
                            retry_after: None,
                            alive: true,
                        }));
                        return Ok(());
                    }
                };
                let limits = wire::RateLimits::parse(result)
                    .ok_or(SourceFailure::fatal(IssueCode::InvalidResponse))?;
                let changed = matches!(
                    (&self.account_id, &limits.account_id),
                    (Some(known), Some(current)) if known != current
                );
                if changed {
                    (self.events)(SourceEvent::IdentityChanged);
                    return Ok(());
                }
                self.account_id = limits.account_id.clone().or(self.account_id.take());
                let buckets = limits.into_buckets(Timestamp::now());
                (self.events)(SourceEvent::Reading(buckets));
                self.read_if_wanted()
            }
            // Answers to requests that are no longer relevant.
            _ => Ok(()),
        }
    }

    fn notified(&self, name: &str, params: &Value) {
        let event = match name {
            notification::RATE_LIMITS_UPDATED => {
                match wire::parse_update(params, Timestamp::now()) {
                    Some(bucket) => SourceEvent::Partial(bucket),
                    None => SourceEvent::Outdated,
                }
            }
            notification::ACCOUNT_UPDATED if wire::is_same_owner_update(params) => return,
            // With a known account the next reading decides. Without one it is unsafe
            // to connect old and new numbers.
            notification::ACCOUNT_UPDATED if self.account_id.is_some() => SourceEvent::Outdated,
            notification::ACCOUNT_UPDATED => SourceEvent::IdentityChanged,
            _ => return,
        };
        (self.events)(event);
    }

    fn read_if_wanted(&mut self) -> Outcome {
        if self.reading_wanted && self.step == Step::Idle {
            self.reading_wanted = false;
            let id = self.request(method::ACCOUNT_READ, json!({ "refreshToken": false }))?;
            self.step = Step::ReadingAccount(id);
        }
        Ok(())
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn request(&mut self, method: &str, params: Value) -> Outcome<u64> {
        let id = self.take_id();
        self.send(&wire::request(id, method, params))?;
        Ok(id)
    }

    fn send(&mut self, message: &Value) -> Outcome {
        write_message(&mut self.process, message)
            .map_err(|_| SourceFailure::fatal(IssueCode::ConnectionLost))
    }
}

fn refused(error: &wire::RemoteError) -> SourceFailure {
    SourceFailure::fatal(if error.is_unknown_method() {
        IssueCode::CliIncompatible
    } else {
        IssueCode::InvalidResponse
    })
}
