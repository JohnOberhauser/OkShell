use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct PrivacyConfig {
    /// Show when an app is recording from a microphone.
    pub microphone: bool,
    /// Show when a camera is in use.
    pub camera: bool,
    /// Show when a monitor, window or region is being captured.
    pub screen: bool,
}

impl Default for PrivacyConfig {
    fn default() -> Self {
        Self {
            microphone: true,
            camera: true,
            screen: true,
        }
    }
}
