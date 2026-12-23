use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ClickActions, UsageClickAction};

/// Used by both the bar and the menu network usage widgets.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct NetworkUsageConfig {
    /// The speed, in Mbit/s, at which the indicator is full. The scale is logarithmic,
    /// so slow traffic stays visible even with a high maximum.
    pub max_speed_mbps: u32,
}

impl Default for NetworkUsageConfig {
    fn default() -> Self {
        Self {
            max_speed_mbps: 1000,
        }
    }
}

/// The bar widget's config. The menu widget isn't clickable.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct NetworkUsageBarConfig {
    #[serde(flatten)]
    pub usage: NetworkUsageConfig,
    #[serde(flatten)]
    pub clicks: ClickActions<UsageClickAction>,
}
