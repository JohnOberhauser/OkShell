mod content_fit;
mod cycle;

pub use content_fit::*;
pub use cycle::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::ThemeFilterStrength;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Wallpaper {
    pub wallpaper_dir: String,
    pub content_fit: ContentFit,
    pub apply_theme_filter: bool,
    pub theme_filter_strength: ThemeFilterStrength,
    /// Change to another wallpaper from `wallpaper_dir` automatically.
    pub cycle_enabled: bool,
    /// Time between wallpapers, in `cycle_interval_unit`. At least 5 seconds.
    pub cycle_interval: u32,
    /// Unit of `cycle_interval`.
    pub cycle_interval_unit: CycleUnit,
    /// Whether to go through the wallpapers by file name or at random.
    pub cycle_order: CycleOrder,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            wallpaper_dir: "".to_string(),
            content_fit: ContentFit::Cover,
            apply_theme_filter: false,
            theme_filter_strength: ThemeFilterStrength::new(1.0),
            cycle_enabled: false,
            cycle_interval: 30,
            cycle_interval_unit: CycleUnit::Minutes,
            cycle_order: CycleOrder::InOrder,
        }
    }
}
