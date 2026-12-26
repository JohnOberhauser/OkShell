use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What OkShell does on its own when removable disks come and go.
/// Needs udisks2.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct RemovableDisks {
    /// Mount a removable disk as soon as it is plugged in.
    pub automount: bool,
    /// Show a notification when a removable disk is plugged in.
    pub notify_on_added: bool,
    /// Show a notification when a removable disk is mounted, with a button
    /// to open it in the file manager.
    pub notify_on_mounted: bool,
    /// Show a notification when a removable disk is unmounted.
    pub notify_on_unmounted: bool,
}

impl Default for RemovableDisks {
    fn default() -> Self {
        Self {
            automount: false,
            notify_on_added: true,
            notify_on_mounted: true,
            notify_on_unmounted: true,
        }
    }
}
