mod position;

pub use position::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Notifications {
    pub notification_position: NotificationPosition,
    pub popup_window_margins: i32,
    /// Glob patterns matched against the sending app's name. Matching
    /// notifications are blocked.
    pub blocked_apps: Vec<String>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            notification_position: NotificationPosition::Right,
            popup_window_margins: 0,
            blocked_apps: Vec::new(),
        }
    }
}
