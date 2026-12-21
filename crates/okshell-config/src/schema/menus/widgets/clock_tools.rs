use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Lengths of the pomodoro phases.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct ClockToolsConfig {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    /// Focus rounds before a long break.
    pub rounds: u32,
}

impl Default for ClockToolsConfig {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            rounds: 4,
        }
    }
}
