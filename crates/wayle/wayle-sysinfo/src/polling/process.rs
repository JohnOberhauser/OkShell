use std::{
    ffi::{OsStr, OsString},
    sync::Arc,
    time::Duration,
};

use sysinfo::{
    MINIMUM_CPU_UPDATE_INTERVAL, Pid, Process, ProcessRefreshKind, ProcessStatus,
    ProcessesToUpdate, System, UpdateKind, Users,
};
use tokio::{task::spawn_blocking, time::sleep};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, warn};
use wayle_core::Property;

use crate::types::{ProcessData, ProcessState};

/// The kernel cuts process names off at this many bytes.
const KERNEL_NAME_LENGTH: usize = 15;

pub(crate) fn spawn(
    token: CancellationToken,
    processes: Property<Arc<[ProcessData]>>,
    poll_interval: Duration,
) {
    tokio::spawn(async move {
        tokio::select! {
            () = token.cancelled() => debug!("Process polling cancelled"),
            () = poll(processes, poll_interval) => {}
        }
    });
}

async fn poll(processes: Property<Arc<[ProcessData]>>, poll_interval: Duration) {
    loop {
        processes.wait_for_subscribers().await;

        // Start over after every pause, or the first CPU usage would be the average
        // over the whole pause.
        let mut reader = match ProcessReader::new() {
            Ok(reader) => reader,
            Err(err) => {
                warn!(error = %err, "process information unavailable");
                return;
            }
        };
        // CPU usage is measured between two reads, so the first one has none.
        let mut first_read = true;

        while processes.has_subscribers() {
            // This opens a few files per process.
            let read = spawn_blocking(move || {
                let data = reader.read();
                (reader, data)
            });
            let data;
            (reader, data) = match read.await {
                Ok(result) => result,
                Err(err) => {
                    error!(error = %err, "cannot read processes");
                    return;
                }
            };

            if first_read {
                first_read = false;
                sleep(MINIMUM_CPU_UPDATE_INTERVAL).await;
            } else {
                processes.set(data);
                sleep(poll_interval).await;
            }
        }
    }
}

pub(crate) struct ProcessReader {
    system: System,
    users: Option<Users>,
}

impl ProcessReader {
    pub(crate) fn new() -> Result<Self, sysinfo::Error> {
        Ok(Self {
            system: System::new()?,
            // Without user names, the IDs are shown.
            users: Users::new_with_refreshed_list()
                .inspect_err(|err| warn!(error = %err, "user names unavailable"))
                .ok(),
        })
    }

    fn read(&mut self) -> Arc<[ProcessData]> {
        self.refresh(ProcessesToUpdate::All);
        self.system
            .processes()
            .values()
            .map(|process| self.data(process))
            .collect()
    }

    /// Reads one process, without its CPU usage.
    pub(crate) fn read_one(&mut self, pid: u32) -> Option<ProcessData> {
        let pid = Pid::from_u32(pid);
        self.refresh(ProcessesToUpdate::Some(&[pid]));
        self.system.process(pid).map(|process| self.data(process))
    }

    fn refresh(&mut self, processes: ProcessesToUpdate<'_>) {
        self.system.refresh_processes_specifics(
            processes,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                // Both can change while a process runs.
                .with_user(UpdateKind::Always)
                .with_cmd(UpdateKind::Always)
                .without_tasks(),
        );
    }

    fn data(&self, process: &Process) -> ProcessData {
        let cores = self.system.cpus().len().max(1) as f32;
        ProcessData {
            pid: process.pid().as_u32(),
            parent_pid: process.parent().map(Pid::as_u32),
            name: full_name(process.name(), process.cmd()),
            command: process
                .cmd()
                .join(OsStr::new(" "))
                .to_string_lossy()
                .trim_end()
                .to_owned(),
            user: self.user_name(process),
            state: state(process.status()),
            start_time: process.start_time(),
            memory_bytes: process.memory(),
            cpu_percent: process.cpu_usage() / cores,
        }
    }

    fn user_name(&self, process: &Process) -> String {
        // The effective user is the one whose permissions apply, like in ps and top.
        let Some(id) = process.effective_user_id().or_else(|| process.user_id()) else {
            return String::new();
        };
        self.users
            .as_ref()
            .and_then(|users| users.get_user_by_id(id))
            .map_or_else(|| id.to_string(), |user| user.name().to_owned())
    }
}

fn state(status: ProcessStatus) -> ProcessState {
    match status {
        ProcessStatus::Run | ProcessStatus::Waking => ProcessState::Running,
        ProcessStatus::Sleep => ProcessState::Sleeping,
        ProcessStatus::UninterruptibleDiskSleep => ProcessState::WaitingForDisk,
        ProcessStatus::Idle | ProcessStatus::Parked => ProcessState::Idle,
        ProcessStatus::Stop | ProcessStatus::Tracing => ProcessState::Paused,
        ProcessStatus::Zombie | ProcessStatus::Dead => ProcessState::Zombie,
        _ => ProcessState::Unknown,
    }
}

/// Completes a name the kernel cut off, using the command line.
fn full_name(name: &OsStr, cmd: &[OsString]) -> String {
    let name = name.to_string_lossy();
    if name.len() >= KERNEL_NAME_LENGTH
        && let Some(program) = cmd.first().map(|arg| arg.to_string_lossy())
        // Some programs replace their arguments with a single string.
        && let Some(path) = program.split_whitespace().next()
        && let Some(file_name) = path.rsplit('/').next()
        && file_name.starts_with(&*name)
    {
        return file_name.to_owned();
    }
    name.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(name: &str, cmd: &[&str]) -> String {
        let cmd: Vec<OsString> = cmd.iter().map(OsString::from).collect();
        full_name(OsStr::new(name), &cmd)
    }

    #[test]
    fn cut_off_names_are_completed() {
        assert_eq!(
            name("xdg-desktop-por", &["/usr/lib/xdg-desktop-portal", "-v"]),
            "xdg-desktop-portal"
        );
        assert_eq!(
            name("a-long-program-", &["/opt/a-long-program-name --type=x/y"]),
            "a-long-program-name"
        );
    }

    #[test]
    fn other_names_are_kept() {
        assert_eq!(name("bash", &["/usr/bin/bash-wrapper"]), "bash");
        assert_eq!(name("kworker/u64:1-e", &[]), "kworker/u64:1-e");
        assert_eq!(
            name("Isolated Web Co", &["/usr/lib/firefox"]),
            "Isolated Web Co"
        );
    }

    #[test]
    fn reads_this_process() {
        let mut reader = ProcessReader::new().ok();
        let processes = reader.as_mut().map(ProcessReader::read).unwrap_or_default();
        let own = processes.iter().find(|p| p.pid == std::process::id());
        assert!(own.is_some_and(|p| p.memory_bytes > 0 && !p.command.is_empty()));
    }

    #[tokio::test]
    async fn cpu_usage_is_a_share_of_all_cores() {
        let processes = Property::new(Arc::default());
        let token = CancellationToken::new();
        let mut updates = Box::pin(processes.watch());
        spawn(token.clone(), processes.clone(), Duration::from_millis(300));

        let stop = CancellationToken::new();
        let busy = spawn_blocking({
            let stop = stop.clone();
            move || while !stop.is_cancelled() {}
        });
        let mut usage = 0.0;
        while usage == 0.0 {
            if futures::StreamExt::next(&mut updates).await.is_none() {
                break;
            }
            let data = processes.get();
            usage = data
                .iter()
                .find(|p| p.pid == std::process::id())
                .map_or(0.0, |p| p.cpu_percent);
        }
        stop.cancel();
        let _ = busy.await;
        token.cancel();
        assert!(usage > 0.0 && usage <= 100.0, "{usage}");
    }
}
