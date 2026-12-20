use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct BluetoothMenuWidgetConfig {
    /// Always show the device list and hide the expand button.
    pub always_expanded: bool,
}
