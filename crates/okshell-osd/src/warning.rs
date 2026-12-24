//! A notification that's replaced by the next one of its kind, and withdrawn
//! once it no longer applies.

use gtk4::glib;
use notify_rust::Notification;
use okshell_services::notification_service;
use std::cell::RefCell;
use std::thread::LocalKey;
use tracing::error;

/// The warning of one kind that's on screen, if any. Lives on the main thread.
#[derive(Default)]
pub(crate) struct Shown {
    /// Counts warnings, to recognize one that was replaced before it appeared.
    current: u64,
    notification_id: Option<u32>,
}

type Slot = &'static LocalKey<RefCell<Shown>>;

/// Replaces the previous warning in `slot`, if there is one.
pub(crate) fn show(slot: Slot, build: impl FnOnce() -> Notification + Send + 'static) {
    clear(slot);
    let warning = slot.with_borrow(|shown| shown.current);

    // Showing blocks on D-Bus, and the notification server is this process.
    std::thread::spawn(move || match build().appname("okshell").show() {
        Ok(handle) => {
            let id = handle.id();
            glib::MainContext::default().invoke(move || shown(slot, warning, id));
        }
        Err(e) => error!("Failed to show a warning: {e}"),
    });
}

fn shown(slot: Slot, warning: u64, id: u32) {
    let still_needed = slot.with_borrow_mut(|shown| {
        let still_needed = shown.current == warning;
        if still_needed {
            shown.notification_id = Some(id);
        }
        still_needed
    });
    if !still_needed {
        close(id);
    }
}

pub(crate) fn clear(slot: Slot) {
    let id = slot.with_borrow_mut(|shown| {
        shown.current += 1;
        shown.notification_id.take()
    });
    if let Some(id) = id {
        close(id);
    }
}

fn close(id: u32) {
    let notifications = notification_service().notifications.get();
    if let Some(notification) = notifications.iter().find(|n| n.id == id) {
        notification.dismiss();
    }
}
