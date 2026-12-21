use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

// The aliases are the names from before popups could go at the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum NotificationPosition {
    #[serde(alias = "Left")]
    TopLeft,
    #[serde(alias = "Center")]
    TopCenter,
    #[serde(alias = "Right")]
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl_patch_field!(NotificationPosition);

impl NotificationPosition {
    pub fn to_index(&self) -> u32 {
        match self {
            NotificationPosition::TopLeft => 0,
            NotificationPosition::TopCenter => 1,
            NotificationPosition::TopRight => 2,
            NotificationPosition::BottomLeft => 3,
            NotificationPosition::BottomCenter => 4,
            NotificationPosition::BottomRight => 5,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => NotificationPosition::TopLeft,
            1 => NotificationPosition::TopCenter,
            2 => NotificationPosition::TopRight,
            3 => NotificationPosition::BottomLeft,
            4 => NotificationPosition::BottomCenter,
            _ => NotificationPosition::BottomRight,
        }
    }

    /// Whether popups stack up from the bottom of the screen.
    pub fn is_bottom(&self) -> bool {
        matches!(
            self,
            NotificationPosition::BottomLeft
                | NotificationPosition::BottomCenter
                | NotificationPosition::BottomRight
        )
    }

    pub fn display_name(&self) -> String {
        match self {
            NotificationPosition::TopLeft => t!("notification-position-top-left"),
            NotificationPosition::TopCenter => t!("notification-position-top-center"),
            NotificationPosition::TopRight => t!("notification-position-top-right"),
            NotificationPosition::BottomLeft => t!("notification-position-bottom-left"),
            NotificationPosition::BottomCenter => t!("notification-position-bottom-center"),
            NotificationPosition::BottomRight => t!("notification-position-bottom-right"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [NotificationPosition] {
        &[
            NotificationPosition::TopLeft,
            NotificationPosition::TopCenter,
            NotificationPosition::TopRight,
            NotificationPosition::BottomLeft,
            NotificationPosition::BottomCenter,
            NotificationPosition::BottomRight,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_names_still_load() {
        for (name, position) in [
            ("Left", NotificationPosition::TopLeft),
            ("Center", NotificationPosition::TopCenter),
            ("Right", NotificationPosition::TopRight),
        ] {
            let loaded: NotificationPosition = serde_yaml::from_str(name).unwrap();
            assert_eq!(loaded, position);
        }
    }

    #[test]
    fn indexes_match_the_list() {
        for (idx, position) in NotificationPosition::all().iter().enumerate() {
            assert_eq!(position.to_index(), idx as u32);
            assert_eq!(NotificationPosition::from_index(idx as u32), *position);
        }
    }
}
