use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
pub enum NotificationPosition {
    Left,
    Right,
    Center,
}

impl_patch_field!(NotificationPosition);

impl NotificationPosition {
    pub fn to_index(&self) -> u32 {
        match self {
            NotificationPosition::Left => 0,
            NotificationPosition::Right => 1,
            NotificationPosition::Center => 2,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => NotificationPosition::Left,
            1 => NotificationPosition::Right,
            _ => NotificationPosition::Center,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            NotificationPosition::Left => t!("notification-position-left"),
            NotificationPosition::Right => t!("notification-position-right"),
            NotificationPosition::Center => t!("notification-position-center"),
        }
    }

    pub fn display_names() -> Vec<String> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [NotificationPosition] {
        &[
            NotificationPosition::Left,
            NotificationPosition::Right,
            NotificationPosition::Center,
        ]
    }
}
