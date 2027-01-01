use std::{io, os::fd::OwnedFd};

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};

use crate::{polling::process::ProcessReader, types::ProcessData};

/// A signal that can be sent to a process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSignal {
    /// Asks the process to quit.
    Terminate,
    /// Ends the process immediately. It can't clean up or refuse.
    Kill,
    /// Same as pressing Ctrl+C in a terminal.
    Interrupt,
    /// The terminal was closed. Many services reload their config instead.
    Hangup,
    /// Quits and leaves a core dump.
    Quit,
    /// Pauses the process until it gets [`Continue`](Self::Continue).
    Stop,
    /// Resumes a paused process.
    Continue,
    /// Has a different meaning in every program.
    User1,
    /// Has a different meaning in every program.
    User2,
}

impl ProcessSignal {
    /// The usual name, like "SIGTERM".
    pub fn name(self) -> &'static str {
        match self {
            Self::Terminate => "SIGTERM",
            Self::Kill => "SIGKILL",
            Self::Interrupt => "SIGINT",
            Self::Hangup => "SIGHUP",
            Self::Quit => "SIGQUIT",
            Self::Stop => "SIGSTOP",
            Self::Continue => "SIGCONT",
            Self::User1 => "SIGUSR1",
            Self::User2 => "SIGUSR2",
        }
    }
}

impl From<ProcessSignal> for Signal {
    fn from(signal: ProcessSignal) -> Self {
        match signal {
            ProcessSignal::Terminate => Self::TERM,
            ProcessSignal::Kill => Self::KILL,
            ProcessSignal::Interrupt => Self::INT,
            ProcessSignal::Hangup => Self::HUP,
            ProcessSignal::Quit => Self::QUIT,
            ProcessSignal::Stop => Self::STOP,
            ProcessSignal::Continue => Self::CONT,
            ProcessSignal::User1 => Self::USR1,
            ProcessSignal::User2 => Self::USR2,
        }
    }
}

/// Keeps hold of one process, so signals can't reach another one that got its ID after
/// it ended.
#[derive(Debug)]
pub struct ProcessHandle {
    pidfd: OwnedFd,
}

impl ProcessHandle {
    /// Takes hold of a process.
    ///
    /// # Errors
    ///
    /// Returns an error if the process has ended.
    pub fn open(process: &ProcessData) -> io::Result<Self> {
        let pid = i32::try_from(process.pid)
            .ok()
            .and_then(Pid::from_raw)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let pidfd = pidfd_open(pid, PidfdFlags::empty())?;

        // The ID may have been reused before it was opened.
        let current = ProcessReader::new()
            .map_err(io::Error::other)?
            .read_one(process.pid);
        if current.is_some_and(|current| current.is_same_process(process)) {
            Ok(Self { pidfd })
        } else {
            Err(io::ErrorKind::NotFound.into())
        }
    }

    /// Sends a signal.
    ///
    /// # Errors
    ///
    /// Returns [`io::ErrorKind::PermissionDenied`] if the process belongs to someone
    /// else, and [`io::ErrorKind::NotFound`] if it has ended.
    pub fn send(&self, signal: ProcessSignal) -> io::Result<()> {
        match pidfd_send_signal(&self.pidfd, signal.into()) {
            Err(rustix::io::Errno::SRCH) => Err(io::ErrorKind::NotFound.into()),
            result => Ok(result?),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{os::unix::process::ExitStatusExt, process::Command};

    use super::*;

    #[test]
    fn signals_reach_the_process_until_it_ends() -> io::Result<()> {
        let mut child = Command::new("sleep").arg("30").spawn()?;
        let data = ProcessReader::new()
            .map_err(io::Error::other)?
            .read_one(child.id());
        let handle = data.as_ref().map(ProcessHandle::open);
        let sent = match &handle {
            Some(Ok(handle)) => handle.send(ProcessSignal::Terminate),
            _ => child.kill(),
        };
        let status = child.wait()?;

        sent?;
        assert_eq!(status.signal(), Some(Signal::TERM.as_raw()));
        let Some(Ok(handle)) = handle else {
            return Err(io::Error::other("could not open the process"));
        };
        let after = handle.send(ProcessSignal::Terminate);
        assert_eq!(after.map_err(|e| e.kind()), Err(io::ErrorKind::NotFound));
        Ok(())
    }

    #[test]
    fn a_reused_id_is_not_opened() {
        let mut data = ProcessReader::new()
            .ok()
            .and_then(|mut reader| reader.read_one(std::process::id()));
        assert!(
            data.as_ref()
                .is_some_and(|d| ProcessHandle::open(d).is_ok())
        );
        if let Some(data) = &mut data {
            data.start_time -= 60;
            assert!(ProcessHandle::open(data).is_err());
        }
    }
}
