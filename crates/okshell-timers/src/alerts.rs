//! Sounds and notifications.

use std::cell::RefCell;

use notify_rust::{Notification, Timeout, Urgency};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use okshell_i18n::t;
use okshell_services::notification_service;
use okshell_sounds::AlarmSound;
use reactive_graph::traits::{GetUntracked, WithUntracked};
use relm4::gtk::glib;
use tracing::error;

use crate::alarm::{AlarmTime, Alarms, SNOOZE_MINUTES};
use crate::pomodoro::PomodoroPhase;
use crate::service::{dismiss_alarm, snooze_alarm, timers_state};

struct RingingAlert {
    since_ms: i64,
    _sound: AlarmSound,
    /// Known once the notification server has answered.
    notification_id: Option<u32>,
}

thread_local! {
    static RINGING: RefCell<Option<RingingAlert>> = const { RefCell::new(None) };
}

pub fn format_alarm_time(time: AlarmTime, format_24_h: bool) -> String {
    let AlarmTime { hour, minute, .. } = time;
    if format_24_h {
        format!("{hour:02}:{minute:02}")
    } else {
        let period = if hour < 12 { "am" } else { "pm" };
        format!("{:02}:{minute:02} {period}", (hour + 11) % 12 + 1)
    }
}

pub(crate) fn timer_finished(missed: bool) {
    if !missed {
        okshell_sounds::play_timer();
    }
    let body = if missed {
        t!("timer-finished-missed")
    } else {
        String::new()
    };
    notify(t!("timer-finished"), body);
}

/// `phase` is the one that comes after the phase that just ended.
pub(crate) fn pomodoro_phase_started(phase: PomodoroPhase, missed: bool) {
    if !missed {
        okshell_sounds::play_timer();
    }
    if phase == PomodoroPhase::Focus {
        notify(t!("pomodoro-break-over"), t!("pomodoro-break-over-body"));
    } else {
        let minutes =
            timers_state().with_untracked(|s| s.pomodoro.settings.duration_ms(phase)) / 60_000;
        notify(
            t!("pomodoro-break-started"),
            t!("pomodoro-break-started-body", minutes = minutes),
        );
    }
}

pub(crate) fn alarm_missed(time: AlarmTime) {
    notify(
        t!("alarm-missed"),
        t!("alarm-missed-body", time = configured_time(time)),
    );
}

/// Plays the sound and shows a notification to stop it from, until
/// [`sync_ringing`] sees that the alarm no longer rings.
pub(crate) fn alarm_ringing(alarms: &Alarms) {
    let (Some(ringing), Some(time)) = (&alarms.ringing, alarms.ringing_time()) else {
        return;
    };
    let since_ms = ringing.since_ms;
    RINGING.replace(Some(RingingAlert {
        since_ms,
        _sound: okshell_sounds::play_alarm(),
        notification_id: None,
    }));

    let body = configured_time(time);
    std::thread::spawn(move || {
        let handle = Notification::new()
            .summary(&t!("alarm-ringing"))
            .body(&body)
            .appname("okshell")
            .urgency(Urgency::Critical)
            .timeout(Timeout::Never)
            .action("snooze", &t!("alarm-snooze", minutes = SNOOZE_MINUTES))
            .action("dismiss", &t!("alarm-dismiss"))
            .show();
        let handle = match handle {
            Ok(handle) => handle,
            Err(e) => {
                error!("Failed to show the alarm notification: {e}");
                return;
            }
        };

        let id = handle.id();
        glib::MainContext::default().invoke(move || notification_shown(since_ms, id));

        handle.wait_for_action(|action| {
            let snooze = action == "snooze";
            glib::MainContext::default().invoke(move || {
                // Closing also ends up here, when the alarm was stopped from
                // the widget. By then another one may be ringing.
                if !is_ringing(since_ms) {
                    return;
                }
                if snooze {
                    snooze_alarm();
                } else {
                    dismiss_alarm();
                }
            });
        });
    });
}

/// Stops the sound and closes the notification if the alarm they are for no
/// longer rings.
pub(crate) fn sync_ringing(alarms: &Alarms) {
    let since_ms = alarms.ringing.as_ref().map(|r| r.since_ms);
    let stopped = RINGING.with_borrow_mut(|alert| alert.take_if(|a| Some(a.since_ms) != since_ms));
    if let Some(id) = stopped.and_then(|alert| alert.notification_id) {
        close_notification(id);
    }
}

fn notification_shown(since_ms: i64, id: u32) {
    let still_ringing = RINGING.with_borrow_mut(|alert| {
        let alert = alert.as_mut().filter(|a| a.since_ms == since_ms);
        alert.map(|a| a.notification_id = Some(id)).is_some()
    });
    if !still_ringing {
        close_notification(id);
    }
}

fn close_notification(id: u32) {
    let notifications = notification_service().notifications.get();
    if let Some(notification) = notifications.iter().find(|n| n.id == id) {
        notification.dismiss();
    }
}

fn is_ringing(since_ms: i64) -> bool {
    RINGING.with_borrow(|alert| alert.as_ref().is_some_and(|a| a.since_ms == since_ms))
}

fn configured_time(time: AlarmTime) -> String {
    let format_24_h = config_manager()
        .config()
        .general()
        .clock_format_24_h()
        .get_untracked();
    format_alarm_time(time, format_24_h)
}

fn notify(summary: String, body: String) {
    // Showing blocks on D-Bus, and the notification server is this process.
    std::thread::spawn(move || {
        if let Err(e) = Notification::new()
            .summary(&summary)
            .body(&body)
            .appname("okshell")
            .show()
        {
            error!("Failed to show a notification: {e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alarm_times() {
        let time = |hour, minute| AlarmTime {
            hour,
            minute,
            days: 0,
        };
        assert_eq!(format_alarm_time(time(7, 5), true), "07:05");
        assert_eq!(format_alarm_time(time(0, 5), false), "12:05 am");
        assert_eq!(format_alarm_time(time(12, 0), false), "12:00 pm");
        assert_eq!(format_alarm_time(time(23, 59), false), "11:59 pm");
    }
}
