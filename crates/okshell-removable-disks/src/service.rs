//! Background handling of removable disks: notifications when a disk is
//! plugged in, mounted or unmounted, and optional automounting. Runs once
//! for the whole shell, independent of any bar widget.

use crate::udisks::{
    RemovableVolume, mount_volume, open_in_file_manager, show_notification, watch_removable_volumes,
};
use notify_rust::Notification;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::{GeneralStoreFields, RemovableDisksStoreFields};
use okshell_i18n::t;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib;
use std::collections::HashMap;
use std::path::PathBuf;

/// Watches UDisks2 for the life of the shell. Disks already attached at
/// startup get no "connected" notification, but are mounted if automount
/// is on (which then sends the usual mounted notification).
pub async fn run_removable_disks_service() {
    let mut known: Option<HashMap<String, RemovableVolume>> = None;

    watch_removable_volumes(|volumes| {
        match &known {
            Some(previous) => handle_changes(previous, &volumes),
            None => handle_startup(&volumes),
        }
        known = Some(
            volumes
                .into_iter()
                .map(|volume| (volume.object_path.clone(), volume))
                .collect(),
        );
    })
    .await;
}

fn handle_startup(volumes: &[RemovableVolume]) {
    let automount_enabled = config_manager()
        .config()
        .general()
        .removable_disks()
        .automount()
        .get_untracked();

    if automount_enabled {
        volumes
            .iter()
            .filter(|volume| !volume.is_mounted())
            .for_each(automount);
    }
}

fn handle_changes(previous: &HashMap<String, RemovableVolume>, current: &[RemovableVolume]) {
    let settings = config_manager()
        .config()
        .general()
        .removable_disks()
        .get_untracked();

    for volume in current {
        let old = previous.get(&volume.object_path);

        if old.is_none() && settings.notify_on_added {
            notify_added(volume);
        }

        let was_mounted = old.is_some_and(RemovableVolume::is_mounted);
        match (was_mounted, volume.mount_point()) {
            (false, Some(mount_point)) if settings.notify_on_mounted => {
                notify_mounted(volume, mount_point.clone());
            }
            (true, None) if settings.notify_on_unmounted => notify_unmounted(volume),
            (false, None) if old.is_none() && settings.automount => automount(volume),
            _ => {}
        }
    }
}

/// The mount itself shows up as a change, which sends the mounted
/// notification; only a failure needs reporting here.
fn automount(volume: &RemovableVolume) {
    let object_path = volume.object_path.clone();
    let label = volume.label.clone();
    tokio::spawn(async move {
        if let Err(message) = mount_volume(&object_path).await {
            show_notification(
                t!("removable-disk-mount-failed", label = label.as_str()),
                message,
            );
        }
    });
}

fn notify_added(volume: &RemovableVolume) {
    let size = glib::format_size(volume.size);
    show_notification(
        t!("removable-disk-added-summary"),
        t!(
            "removable-disk-added-body",
            label = volume.label.as_str(),
            size = size.as_str()
        ),
    );
}

fn notify_unmounted(volume: &RemovableVolume) {
    show_notification(
        t!("removable-disk-unmounted-summary"),
        t!(
            "removable-disk-unmounted-body",
            label = volume.label.as_str()
        ),
    );
}

fn notify_mounted(volume: &RemovableVolume, mount_point: PathBuf) {
    let label = volume.label.clone();
    std::thread::spawn(move || {
        let path = mount_point.display().to_string();
        let handle = Notification::new()
            .summary(&t!("removable-disk-mounted-summary"))
            .body(&t!(
                "removable-disk-mounted-body",
                label = label.as_str(),
                path = path.as_str()
            ))
            .appname("okshell")
            .icon("usb-symbolic")
            .action("open", &t!("removable-disk-open"))
            .show();

        if let Ok(handle) = handle {
            handle.wait_for_action(|action| {
                if action == "open" {
                    open_in_file_manager(label.clone(), mount_point.clone());
                }
            });
        }
    });
}
