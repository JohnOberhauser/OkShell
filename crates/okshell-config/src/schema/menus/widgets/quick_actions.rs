use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::widget_enum;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema, Default)]
#[serde(default)]
pub struct QuickActionsConfig {
    pub widgets: Vec<QuickActionWidget>,
}

widget_enum! {
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum QuickActionWidget {
        AirplaneMode => "quick-action-airplane-mode",
        DoNotDisturb => "quick-action-do-not-disturb",
        Hibernate => "quick-action-hibernate",
        HyprPicker => "quick-action-hypr-picker",
        IdleInhibitor => "quick-action-idle-inhibitor",
        Lock => "quick-action-lock",
        Logout => "quick-action-logout",
        Nightlight => "quick-action-nightlight",
        Reboot => "quick-action-reboot",
        Settings => "quick-action-settings",
        Shutdown => "quick-action-shutdown",
        Suspend => "quick-action-suspend",
    }
}

impl QuickActionWidget {
    pub fn action_name(&self) -> String {
        self.variant_name().to_lowercase()
    }
}
