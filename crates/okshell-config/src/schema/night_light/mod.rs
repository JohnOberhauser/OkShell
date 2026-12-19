use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::TimeOfDay;

/// Lowest color temperature, in Kelvin, the night light accepts.
pub const TEMPERATURE_MIN: u32 = 1000;
/// Highest color temperature, in Kelvin, the night light accepts.
pub const TEMPERATURE_MAX: u32 = 10000;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct NightLight {
    /// Color temperature in Kelvin while the night light is off. 6600 leaves
    /// colors unchanged. Clamped to 1000 - 10000.
    pub default_temperature: u32,
    /// Color temperature in Kelvin while the night light is on. Lower values
    /// are warmer. Clamped to 1000 - 10000.
    pub night_temperature: u32,
    /// Turn the night light on and off automatically at the times below. It
    /// can still be toggled by hand in between.
    pub schedule_enabled: bool,
    /// When the schedule turns the night light on, 24-hour "HH:MM".
    pub schedule_on_time: TimeOfDay,
    /// When the schedule turns the night light off, 24-hour "HH:MM". May be
    /// earlier than the on time, for a window that crosses midnight.
    pub schedule_off_time: TimeOfDay,
}

impl Default for NightLight {
    fn default() -> Self {
        Self {
            default_temperature: 6600,
            night_temperature: 5500,
            schedule_enabled: false,
            schedule_on_time: TimeOfDay::new(20, 0).unwrap(),
            schedule_off_time: TimeOfDay::new(7, 0).unwrap(),
        }
    }
}
