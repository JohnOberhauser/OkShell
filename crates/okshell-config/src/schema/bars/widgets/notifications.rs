use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ClickActions, NotificationsClickAction};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct NotificationsConfig {
    /// Show a red dot on the icon while there are unread notifications.
    pub show_alert_dot: bool,
    #[serde(flatten)]
    pub clicks: ClickActions<NotificationsClickAction>,
}

impl Default for NotificationsConfig {
    fn default() -> Self {
        Self {
            show_alert_dot: true,
            clicks: ClickActions::default(),
        }
    }
}
