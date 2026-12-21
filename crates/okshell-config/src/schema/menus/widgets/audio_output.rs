use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct AudioOutputMenuWidgetConfig {
    /// Always show the output device list and hide the expand button.
    pub always_expanded: bool,
}
