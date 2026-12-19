use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct NotificationsConfig {
    /// Show a red dot on the icon while there are unread notifications.
    pub show_alert_dot: bool,
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            show_alert_dot: true,
        }
    }
}
