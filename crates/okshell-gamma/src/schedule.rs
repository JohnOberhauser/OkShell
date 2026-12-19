//! Turns the night light on and off at the configured times.
//!
//! The schedule only sets the state at these moments, so the user can still
//! toggle the night light by hand in between:
//! - when the schedule is first set up (shell startup),
//! - when the schedule config changes (enabled, on time or off time),
//! - when the clock crosses the on or off time.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::TimeOfDay;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::night_light::NightLightStoreFields;
use reactive_graph::effect::Effect;
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::glib;

use crate::GammaService;

/// How often the clock is checked against the schedule.
///
/// Polling, instead of one timer set for the next on/off time, also catches
/// suspend/resume and wall-clock changes (timezone, NTP), which a timer on the
/// monotonic clock would miss.
const CHECK_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Clone, Copy)]
struct Schedule {
    enabled: bool,
    on: TimeOfDay,
    off: TimeOfDay,
}

impl Schedule {
    fn read(tracked: bool) -> Self {
        let night_light = config_manager().config().night_light();
        if tracked {
            Self {
                enabled: night_light.clone().schedule_enabled().get(),
                on: night_light.clone().schedule_on_time().get(),
                off: night_light.schedule_off_time().get(),
            }
        } else {
            Self {
                enabled: night_light.clone().schedule_enabled().get_untracked(),
                on: night_light.clone().schedule_on_time().get_untracked(),
                off: night_light.schedule_off_time().get_untracked(),
            }
        }
    }

    /// Whether the night light should be on at `now`, or `None` when the
    /// schedule is off or its window is empty (on time equals off time).
    fn wanted(&self, now: TimeOfDay) -> Option<bool> {
        if !self.enabled || self.on == self.off {
            return None;
        }
        Some(in_window(self.on, self.off, now))
    }
}

/// Whether `now` falls in `[on, off)`, wrapping past midnight when `off` is
/// earlier than `on`.
fn in_window(on: TimeOfDay, off: TimeOfDay, now: TimeOfDay) -> bool {
    if on <= off {
        on <= now && now < off
    } else {
        now >= on || now < off
    }
}

fn now_local() -> Option<TimeOfDay> {
    let now = glib::DateTime::now_local().ok()?;
    TimeOfDay::new(now.hour() as u8, now.minute() as u8)
}

/// Starts following the schedule. Must be called on the GTK main thread.
pub(crate) fn start(service: GammaService) {
    // What the schedule wanted at the last check. The state is only set when
    // this changes, so a manual toggle lasts until the next on/off time.
    let last_wanted: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));

    // Runs at startup and whenever the schedule config changes: apply it now.
    let last = last_wanted.clone();
    let s = service.clone();
    Effect::new(move |_| {
        let schedule = Schedule::read(true);
        let wanted = now_local().and_then(|now| schedule.wanted(now));
        if let Some(enabled) = wanted {
            s.set_enabled(enabled);
        }
        last.set(wanted);
    });

    // Apply it when the clock crosses an on/off time.
    glib::timeout_add_local(CHECK_INTERVAL, move || {
        if let Some(now) = now_local() {
            let wanted = Schedule::read(false).wanted(now);
            if wanted != last_wanted.get() {
                if let Some(enabled) = wanted {
                    service.set_enabled(enabled);
                }
                last_wanted.set(wanted);
            }
        }
        glib::ControlFlow::Continue
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(hour: u8, minute: u8) -> TimeOfDay {
        TimeOfDay::new(hour, minute).unwrap()
    }

    #[test]
    fn same_day_window() {
        assert!(!in_window(t(9, 0), t(17, 0), t(8, 59)));
        assert!(in_window(t(9, 0), t(17, 0), t(9, 0)));
        assert!(in_window(t(9, 0), t(17, 0), t(16, 59)));
        assert!(!in_window(t(9, 0), t(17, 0), t(17, 0)));
    }

    #[test]
    fn window_across_midnight() {
        assert!(!in_window(t(20, 0), t(7, 0), t(19, 59)));
        assert!(in_window(t(20, 0), t(7, 0), t(20, 0)));
        assert!(in_window(t(20, 0), t(7, 0), t(0, 0)));
        assert!(in_window(t(20, 0), t(7, 0), t(6, 59)));
        assert!(!in_window(t(20, 0), t(7, 0), t(7, 0)));
    }

    #[test]
    fn disabled_or_empty_schedule_wants_nothing() {
        let off = Schedule {
            enabled: false,
            on: t(20, 0),
            off: t(7, 0),
        };
        assert_eq!(off.wanted(t(22, 0)), None);
        let empty = Schedule {
            enabled: true,
            on: t(8, 0),
            off: t(8, 0),
        };
        assert_eq!(empty.wanted(t(8, 0)), None);
    }
}
