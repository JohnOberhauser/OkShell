/// A running process.
#[derive(Debug, Clone, PartialEq)]
pub struct ProcessData {
    /// Process ID.
    pub pid: u32,

    /// ID of the process that started this one.
    pub parent_pid: Option<u32>,

    /// Name of the executable.
    pub name: String,

    /// Full command line, separated by spaces. Empty for kernel threads.
    pub command: String,

    /// Name of the user running the process, or their ID if they have no name.
    pub user: String,

    /// What the process is doing.
    pub state: ProcessState,

    /// When the process started, in seconds since the Unix epoch. Can be off by a
    /// second or two between readings.
    pub start_time: u64,

    /// Resident memory in bytes, including memory shared with other processes.
    pub memory_bytes: u64,

    /// Share of the whole CPU in percent: 100.0 means every core is busy.
    pub cpu_percent: f32,
}

impl ProcessData {
    /// Whether both are readings of one process, and not of two that had the same ID.
    pub fn is_same_process(&self, other: &Self) -> bool {
        self.pid == other.pid && self.start_time.abs_diff(other.start_time) <= 2
    }
}

/// What a process is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    /// Using the CPU, or ready to.
    Running,
    /// Waiting for something to happen.
    Sleeping,
    /// Waiting for a device, and can't be interrupted.
    WaitingForDisk,
    /// A kernel thread with nothing to do.
    Idle,
    /// Stopped by a signal or a debugger.
    Paused,
    /// Ended, but its parent hasn't noticed yet.
    Zombie,
    /// Anything else.
    Unknown,
}
