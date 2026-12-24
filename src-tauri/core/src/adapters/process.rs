//! Child process that cannot outlive the app.

use std::io;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const EXIT_GRACE: Duration = Duration::from_millis(800);

/// What happens to programs that the child starts itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Descendants {
    EndWithApp,
    /// A sign-in opens the user's browser. That one has to stay open.
    Independent,
}

pub struct OwnedProcess {
    child: Child,
    #[cfg(windows)]
    _job: job::Job,
}

impl OwnedProcess {
    pub fn spawn(
        mut command: Command,
        directory: &Path,
        descendants: Descendants,
    ) -> io::Result<Self> {
        command
            .current_dir(directory)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        #[cfg(windows)]
        {
            let job = job::Job::new(descendants)?;
            let mut child = command.spawn()?;
            if let Err(error) = job.assign(&child) {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
            Ok(Self { child, _job: job })
        }
        #[cfg(not(windows))]
        let _ = descendants;
        #[cfg(not(windows))]
        Ok(Self {
            child: command.spawn()?,
        })
    }

    pub fn child(&mut self) -> &mut Child {
        &mut self.child
    }

    /// Closing stdin is the documented way to end the server. Force is the fallback.
    pub fn stop(mut self) {
        drop(self.child.stdin.take());
        let deadline = Instant::now() + EXIT_GRACE;
        while Instant::now() < deadline {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            thread::sleep(Duration::from_millis(15));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
mod job {
    use std::io;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::process::Child;

    use super::Descendants;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectExtendedLimitInformation, SetInformationJobObject,
    };

    /// The system ends every process in the job when the last handle closes, even if
    /// the app itself crashes.
    pub struct Job(OwnedHandle);

    impl Job {
        pub fn new(descendants: Descendants) -> io::Result<Self> {
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = match descendants {
                Descendants::EndWithApp => JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                Descendants::Independent => {
                    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK
                }
            };
            // SAFETY: the new handle is owned by `OwnedHandle` right away, and the
            // pointer refers to a live value of the size that is passed along.
            unsafe {
                let handle = CreateJobObjectW(None, None)?;
                let job = Self(OwnedHandle::from_raw_handle(handle.0));
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                )?;
                Ok(job)
            }
        }

        pub fn assign(&self, child: &Child) -> io::Result<()> {
            // SAFETY: both handles are open for the duration of the call.
            unsafe {
                AssignProcessToJobObject(
                    HANDLE(self.0.as_raw_handle()),
                    HANDLE(child.as_raw_handle()),
                )?;
            }
            Ok(())
        }
    }
}
