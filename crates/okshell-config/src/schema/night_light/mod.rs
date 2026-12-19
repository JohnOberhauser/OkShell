use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
}

impl Default for NightLight {
    fn default() -> Self {
        Self {
            default_temperature: 6600,
            night_temperature: 5500,
        }
    }
}
