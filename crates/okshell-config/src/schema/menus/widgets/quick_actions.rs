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
        AirplaneMode => "Airplane Mode",
        DoNotDisturb => "Do Not Disturb",
        HyprPicker => "Color Picker",
        IdleInhibitor => "Idle Inhibitor",
        Lock => "Lock",
        Logout => "Logout",
        Nightlight => "Night Light",
        Reboot => "Reboot",
        Settings => "Settings",
        Shutdown => "Shutdown",
    }
}

impl QuickActionWidget {
    pub fn action_name(&self) -> String {
        format!("{:?}", self).to_lowercase()
    }
}
