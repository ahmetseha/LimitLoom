//! Signs in to the user's own Codex through its documented login request. The browser
//! page belongs to OpenAI, and Codex stores the result itself.

use std::io;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::client::{Input, open, write_message};
use super::wire::{self, Incoming, Login, method, notification};
use crate::adapters::process::OwnedProcess;
use crate::application::ports::{SignIn, SignInEvent, SignInSink};

const TIME_FOR_THE_USER: Duration = Duration::from_secs(10 * 60);

const INITIALIZE: u64 = 1;
const START: u64 = 2;
const CANCEL: u64 = 3;

pub struct CodexSignIn {
    queue: Sender<Input>,
    worker: JoinHandle<()>,
}

pub fn start(
    executable: &Path,
    working_directory: &Path,
    events: SignInSink,
) -> io::Result<CodexSignIn> {
    let (mut process, queue, inbox) = open(executable, working_directory)?;
    let worker = thread::Builder::new()
        .name("codex-login".into())
        .spawn(move || {
            let success = run(&mut process, &inbox, &events);
            process.stop();
            if let Some(success) = success {
                events(SignInEvent::Finished { success });
            }
        })?;
    Ok(CodexSignIn { queue, worker })
}

impl SignIn for CodexSignIn {
    fn stop(self: Box<Self>) -> Option<JoinHandle<()>> {
        let _ = self.queue.send(Input::Stop);
        Some(self.worker)
    }
}

/// Whether the user signed in, or `None` when asked to stop.
fn run(process: &mut OwnedProcess, inbox: &Receiver<Input>, events: &SignInSink) -> Option<bool> {
    let deadline = Instant::now() + TIME_FOR_THE_USER;
    let mut login: Option<Login> = None;
    if write_message(process, &wire::initialize(INITIALIZE)).is_err() {
        return Some(false);
    }
    loop {
        let line = match inbox.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Input::Line(line)) => line,
            Ok(Input::ReadLimits) => continue,
            Ok(Input::Stop) => {
                cancel(process, login.as_ref());
                return None;
            }
            Ok(Input::Closed) | Err(_) => {
                cancel(process, login.as_ref());
                return Some(false);
            }
        };
        let Ok(message) = serde_json::from_slice::<Incoming>(&line) else {
            return Some(false);
        };
        let sent = match (message.id, message.method.as_deref()) {
            (Some(id), Some(_)) => write_message(process, &wire::refusal(&id)),
            (Some(id), None) if id == INITIALIZE && message.error.is_none() => {
                write_message(process, &json!({ "method": method::INITIALIZED })).and_then(|()| {
                    let kind = json!({ "type": "chatgpt" });
                    write_message(process, &wire::request(START, method::LOGIN_START, kind))
                })
            }
            (Some(id), None) if id == START => {
                let Some(started) = Login::parse(message.result.unwrap_or(Value::Null)) else {
                    return Some(false);
                };
                events(SignInEvent::OpenBrowser(started.auth_url.clone()));
                login = Some(started);
                Ok(())
            }
            (Some(id), None) if id == INITIALIZE => return Some(false),
            (None, Some(notification::LOGIN_COMPLETED)) => {
                let current = login.as_ref().map(|login| login.login_id.as_str());
                let result =
                    current.and_then(|current| wire::login_result(&message.params, current));
                if result.is_some() {
                    return result;
                }
                Ok(())
            }
            _ => Ok(()),
        };
        if sent.is_err() {
            return Some(false);
        }
    }
}

fn cancel(process: &mut OwnedProcess, login: Option<&Login>) {
    if let Some(login) = login {
        let params = json!({ "loginId": login.login_id });
        let _ = write_message(
            process,
            &wire::request(CANCEL, method::LOGIN_CANCEL, params),
        );
    }
}
