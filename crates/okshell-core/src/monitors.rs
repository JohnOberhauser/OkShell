use crate::relm_app::{Shell, ShellInput, WindowGroup};
use okshell_utils::gtk as utils;
use relm4::gtk::glib::SignalHandlerId;
use relm4::{gtk::gdk, gtk::prelude::DisplayExt, gtk::prelude::*, prelude::*};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub(crate) fn setup_monitor_watcher(sender: &ComponentSender<Shell>) {
    let display = gdk::Display::default().expect("No display");
    let monitors = display.monitors();
    let sender_clone = sender.clone();

    monitors.connect_items_changed(move |model, position, _removed, added| {
        for i in position..position + added {
            if let Some(monitor) = utils::monitor_at_position(model, i) {
                let sender_inner = sender_clone.clone();
                let handler_id: Rc<RefCell<Option<SignalHandlerId>>> = Rc::new(RefCell::new(None));
                let handler_id_clone = handler_id.clone();

                let id = monitor.connect_notify_local(Some("connector"), move |m, _| {
                    if m.connector().is_some() {
                        sender_inner.input(ShellInput::SyncMonitors);
                        if let Some(id) = handler_id_clone.borrow_mut().take() {
                            m.disconnect(id);
                        }
                    }
                });
                *handler_id.borrow_mut() = Some(id);
            }
        }
        sender_clone.input(ShellInput::SyncMonitors);
    });
}

/// What has to change so that there is exactly one window group per connected monitor.
pub(crate) struct MonitorChanges {
    /// Connectors whose window group must be torn down.
    pub remove: Vec<String>,
    /// Monitors that need a new window group, keyed by connector.
    pub add: Vec<(String, gdk::Monitor)>,
}

/// Compare the current window groups against the monitors GDK reports.
///
/// A group is stale when its connector is gone, or when the connector now belongs
/// to a different `gdk::Monitor` object (the output was unplugged and plugged
/// back in between two syncs). A stale group whose connector is still present is
/// both removed and re-added, so its windows bind to the live monitor.
pub(crate) fn compute_monitor_changes(
    window_groups: &HashMap<String, WindowGroup>,
) -> MonitorChanges {
    let display = gdk::Display::default().expect("No display");
    let current: HashMap<String, gdk::Monitor> = utils::list_model_to_monitors(&display.monitors())
        .into_iter()
        .filter_map(|m| m.connector().map(|c| (c.to_string(), m)))
        .collect();

    let remove: Vec<String> = window_groups
        .iter()
        .filter(|(connector, group)| current.get(*connector) != Some(&group.monitor))
        .map(|(connector, _)| connector.clone())
        .collect();

    let add: Vec<(String, gdk::Monitor)> = current
        .into_iter()
        .filter(|(connector, _)| {
            !window_groups.contains_key(connector) || remove.contains(connector)
        })
        .collect();

    MonitorChanges { remove, add }
}
