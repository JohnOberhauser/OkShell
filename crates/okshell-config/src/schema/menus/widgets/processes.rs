use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct ProcessesMenuWidgetConfig {
    /// The height of the list in pixels.
    pub height: u32,
}

impl Default for ProcessesMenuWidgetConfig {
    fn default() -> Self {
        Self { height: 300 }
    }
}
