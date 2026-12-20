//! Removable disks for OkShell, through UDisks2: listing and mounting
//! (used by the bar widget), plus the background service that sends
//! notifications and automounts.

mod service;
mod udisks;

pub use service::run_removable_disks_service;
pub use udisks::{
    RemovableVolume, list_removable_volumes, mount_volume, open_in_file_manager, show_notification,
    spawn_removable_volumes_watcher, unmount_volume, watch_removable_volumes,
};
