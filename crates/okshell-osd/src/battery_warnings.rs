//! Notifications for a battery that's running low.

use gtk4::glib;
use notify_rust::{Notification, Urgency};
use okshell_i18n::t;
use okshell_services::notification_service;
use okshell_utils::battery::get_battery_icon;
use std::cell::RefCell;
use tracing::error;
use wayle_battery::types::DeviceState;

/// Percentages to warn at, highest first. The last one is critical.
const WARN_LEVELS: [u8; 3] = [20, 10, 5];
const CRITICAL_LEVEL: u8 = WARN_LEVELS[WARN_LEVELS.len() - 1];

#[derive(Debug, PartialEq, Eq)]
enum Change {
    /// The battery dropped to this level.
    Warn(u8),
    /// It's being charged, so an earlier warning no longer applies.
    Clear,
}

/// Warns once per level, until the battery is charged again.
#[derive(Debug, Default)]
pub(crate) struct BatteryWarnings {
    /// The lowest level warned about since the battery was last charged.
    warned: Option<u8>,
}

impl BatteryWarnings {
    pub(crate) fn update(&mut self, is_present: bool, state: DeviceState, percentage: f64) {
        match self.next(is_present, state, percentage) {
            Some(Change::Warn(level)) => show(level, percentage),
            Some(Change::Clear) => clear(),
            None => {}
        }
    }

    fn next(&mut self, is_present: bool, state: DeviceState, percentage: f64) -> Option<Change> {
        if !is_present {
            return self.warned.take().map(|_| Change::Clear);
        }
        match state {
            DeviceState::Discharging | DeviceState::Empty => {
                // Only the lowest level reached, so starting at 4% warns once.
                let level = WARN_LEVELS
                    .into_iter()
                    .rfind(|level| percentage <= f64::from(*level))?;
                if self.warned.is_some_and(|warned| warned <= level) {
                    return None;
                }
                self.warned = Some(level);
                Some(Change::Warn(level))
            }
            DeviceState::Charging | DeviceState::FullyCharged | DeviceState::PendingCharge => {
                self.warned.take().map(|_| Change::Clear)
            }
            // Can show up briefly between the others, and says nothing about
            // whether the charger is connected.
            DeviceState::Unknown | DeviceState::PendingDischarge => None,
        }
    }
}

#[derive(Default)]
struct Shown {
    /// Counts warnings, to recognize one that was replaced before it appeared.
    current: u64,
    notification_id: Option<u32>,
}

thread_local! {
    static SHOWN: RefCell<Shown> = RefCell::default();
}

/// Replaces the previous warning, if there is one.
fn show(level: u8, percentage: f64) {
    clear();
    let warning = SHOWN.with_borrow(|shown| shown.current);
    let critical = level == CRITICAL_LEVEL;

    // Showing blocks on D-Bus, and the notification server is this process.
    std::thread::spawn(move || {
        let summary = if critical {
            t!("battery-critical")
        } else {
            t!("battery-low")
        };
        let percent = percentage.round() as i64;
        let handle = Notification::new()
            .summary(&summary)
            .body(&t!("battery-remaining", percent = percent))
            .appname("okshell")
            .icon(get_battery_icon(percentage))
            .urgency(if critical {
                Urgency::Critical
            } else {
                Urgency::Normal
            })
            .show();
        match handle {
            Ok(handle) => {
                let id = handle.id();
                glib::MainContext::default().invoke(move || shown(warning, id));
            }
            Err(e) => error!("Failed to show a battery warning: {e}"),
        }
    });
}

fn shown(warning: u64, id: u32) {
    let still_needed = SHOWN.with_borrow_mut(|shown| {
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

fn clear() {
    let id = SHOWN.with_borrow_mut(|shown| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use DeviceState::{Charging, Discharging, Unknown};

    #[test]
    fn warns_once_per_level() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(warnings.next(true, Discharging, 21.0), None);
        assert_eq!(
            warnings.next(true, Discharging, 20.0),
            Some(Change::Warn(20))
        );
        assert_eq!(warnings.next(true, Discharging, 15.0), None);
        assert_eq!(
            warnings.next(true, Discharging, 10.0),
            Some(Change::Warn(10))
        );
        assert_eq!(warnings.next(true, Discharging, 5.0), Some(Change::Warn(5)));
        assert_eq!(warnings.next(true, Discharging, 1.0), None);
    }

    #[test]
    fn starting_low_warns_about_the_lowest_level_only() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(warnings.next(true, Discharging, 4.0), Some(Change::Warn(5)));
        assert_eq!(warnings.next(true, Discharging, 4.0), None);
    }

    #[test]
    fn a_rising_estimate_does_not_warn_again() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(
            warnings.next(true, Discharging, 10.0),
            Some(Change::Warn(10))
        );
        assert_eq!(warnings.next(true, Discharging, 11.0), None);
        assert_eq!(warnings.next(true, Discharging, 21.0), None);
        assert_eq!(warnings.next(true, Discharging, 10.0), None);
    }

    #[test]
    fn charging_clears_the_warning_and_rearms_it() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(warnings.next(true, Charging, 15.0), None);
        assert_eq!(
            warnings.next(true, Discharging, 15.0),
            Some(Change::Warn(20))
        );
        assert_eq!(warnings.next(true, Charging, 15.0), Some(Change::Clear));
        assert_eq!(warnings.next(true, Charging, 16.0), None);
        assert_eq!(
            warnings.next(true, Discharging, 16.0),
            Some(Change::Warn(20))
        );
    }

    #[test]
    fn an_unknown_state_changes_nothing() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(
            warnings.next(true, Discharging, 20.0),
            Some(Change::Warn(20))
        );
        assert_eq!(warnings.next(true, Unknown, 20.0), None);
        assert_eq!(warnings.next(true, Discharging, 20.0), None);
    }

    #[test]
    fn no_battery_never_warns() {
        let mut warnings = BatteryWarnings::default();
        assert_eq!(warnings.next(false, Discharging, 0.0), None);
    }
}
