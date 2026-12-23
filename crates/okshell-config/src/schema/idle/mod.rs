use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Shortest idle time, in minutes, that can be set.
pub const IDLE_MINUTES_MIN: u32 = 1;
/// Longest idle time, in minutes, that can be set.
pub const IDLE_MINUTES_MAX: u32 = 999;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Idle {
    /// Let OkShell manage idle, in place of a daemon like hypridle. This also
    /// locks the session before sleep and on `loginctl lock-session`, and lets
    /// apps block idle through org.freedesktop.ScreenSaver.
    pub enabled: bool,
    /// Lock the session after `lock_minutes` without input.
    pub lock_enabled: bool,
    /// Minutes without input before locking. Clamped to 1 - 999.
    pub lock_minutes: u32,
    /// Suspend after `suspend_minutes` without input while locked.
    pub suspend_enabled: bool,
    /// Minutes without input before suspending, counted from when the session
    /// was locked. Clamped to 1 - 999.
    pub suspend_minutes: u32,
}

impl Default for Idle {
    fn default() -> Self {
        Self {
            enabled: false,
            lock_enabled: false,
            lock_minutes: 10,
            suspend_enabled: false,
            suspend_minutes: 1,
        }
    }
}
