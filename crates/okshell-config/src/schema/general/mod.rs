mod location_query;
mod removable_disks;
mod save_dirs;
mod temperature_unit;

pub use location_query::*;
pub use removable_disks::*;
pub use save_dirs::{default_screen_recording_dir, default_screenshot_dir};
pub use temperature_unit::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::OrdF64;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct General {
    pub clock_format_24_h: bool,
    pub weather_location_query: LocationQueryConfig,
    pub temperature_unit: TemperatureUnitConfig,
    /// Folder for screenshots; unset means `~/Pictures/Screenshots`. `~` is expanded.
    pub screenshot_directory: Option<String>,
    /// Folder for screen recordings; unset means `~/Videos/ScreenRecordings`. `~` is expanded.
    pub screen_recording_directory: Option<String>,
    pub removable_disks: RemovableDisks,
}

impl Default for General {
    fn default() -> Self {
        Self {
            clock_format_24_h: false,
            weather_location_query: LocationQueryConfig::Coordinates {
                lat: OrdF64(0.0),
                lon: OrdF64(0.0),
            },
            temperature_unit: TemperatureUnitConfig::Metric,
            screenshot_directory: None,
            screen_recording_directory: None,
            removable_disks: RemovableDisks::default(),
        }
    }
}
