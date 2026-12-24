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
    /// Most popups shown at once. Popups from the same app are grouped into
    /// one, which counts once.
    pub max_popups: u32,
    /// Glob patterns matched against the sending app's name. Matching
    /// notifications are blocked.
    pub blocked_apps: Vec<String>,
    /// Tints the icons and pictures on notifications to match a static color
    /// scheme, with the strengths set for app icons.
    pub apply_theme_filter: bool,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            notification_position: NotificationPosition::BottomRight,
            popup_window_margins: 0,
            max_popups: 5,
            blocked_apps: Vec::new(),
            apply_theme_filter: true,
        }
    }
}
