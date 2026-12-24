//! Notifications for a battery that's running low.

use crate::warning::{self, Shown};
use notify_rust::{Notification, Urgency};
use okshell_i18n::t;
use okshell_utils::battery::get_battery_icon;
use std::cell::RefCell;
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
            Some(Change::Clear) => warning::clear(&SHOWN),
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

thread_local! {
    static SHOWN: RefCell<Shown> = RefCell::default();
}

/// Replaces the previous warning, if there is one.
fn show(level: u8, percentage: f64) {
    let critical = level == CRITICAL_LEVEL;
    warning::show(&SHOWN, move || {
        let summary = if critical {
            t!("battery-critical")
        } else {
            t!("battery-low")
        };
        let percent = percentage.round() as i64;
        Notification::new()
            .summary(&summary)
            .body(&t!("battery-remaining", percent = percent))
            .icon(get_battery_icon(percentage))
            .urgency(if critical {
                Urgency::Critical
            } else {
                Urgency::Normal
            })
            .finalize()
    });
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
