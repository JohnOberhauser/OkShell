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
use crate::service::{dismiss_alarm, reset_timer, snooze_alarm, start_timer, timers_state};
use crate::state::{Timer, TimerStatus, TimersState};

const APP_NAME: &str = "okshell";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Alarm,
    Timer,
}

/// A notification that stays up until the alarm or timer is dismissed.
struct Alert {
    source: Source,
    /// Tells one ringing of the source from the next.
    since_ms: i64,
    /// Known once the notification server has answered.
    notification_id: Option<u32>,
}

thread_local! {
    static ALERTS: RefCell<Vec<Alert>> = const { RefCell::new(Vec::new()) };
    /// Shared, so an alarm and a timer don't play over each other.
    static SOUND: RefCell<Option<AlarmSound>> = const { RefCell::new(None) };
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

/// The timer ran out while nobody could have heard it.
pub(crate) fn timer_missed() {
    notify(t!("timer-finished"), t!("timer-finished-missed"));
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

/// Shows a notification to snooze or dismiss the alarm from. The sound is up to
/// [`sync_ringing`].
pub(crate) fn alarm_ringing(alarms: &Alarms) {
    let (Some(ringing), Some(time)) = (&alarms.ringing, alarms.ringing_time()) else {
        return;
    };
    show_alert(
        Source::Alarm,
        ringing.since_ms,
        t!("alarm-ringing"),
        configured_time(time),
        ("snooze", t!("alarm-snooze", minutes = SNOOZE_MINUTES)),
        |snooze| {
            if snooze {
                snooze_alarm();
            } else {
                dismiss_alarm();
            }
        },
    );
}

/// The same for a timer that ran out, to restart or dismiss it from.
pub(crate) fn timer_ringing(timer: &Timer) {
    let TimerStatus::Finished { ended_at_ms, .. } = timer.status else {
        return;
    };
    let duration_ms = timer.duration_ms;
    show_alert(
        Source::Timer,
        ended_at_ms,
        t!("timer-finished"),
        String::new(),
        ("restart", t!("timer-restart")),
        move |restart| {
            if restart {
                start_timer(duration_ms);
            } else {
                reset_timer();
            }
        },
    );
}

/// Shows a notification with `action` and a dismiss button. `on_response` is
/// called on the main thread with whether `action` was chosen; closing the
/// notification counts as dismissing.
fn show_alert(
    source: Source,
    since_ms: i64,
    summary: String,
    body: String,
    action: (&'static str, String),
    on_response: impl FnOnce(bool) + Send + 'static,
) {
    ALERTS.with_borrow_mut(|alerts| {
        alerts.push(Alert {
            source,
            since_ms,
            notification_id: None,
        });
    });

    std::thread::spawn(move || {
        let (action_id, action_label) = action;
        let handle = Notification::new()
            .summary(&summary)
            .body(&body)
            .appname(APP_NAME)
            .urgency(Urgency::Critical)
            .timeout(Timeout::Never)
            .action(action_id, &action_label)
            .action("dismiss", &t!("alarm-dismiss"))
            .show();
        let handle = match handle {
            Ok(handle) => handle,
            Err(e) => {
                error!("Failed to show a notification: {e}");
                return;
            }
        };

        let id = handle.id();
        glib::MainContext::default().invoke(move || notification_shown(source, since_ms, id));

        let mut response = None;
        handle.wait_for_action(|id: &str| response = Some(id == action_id));
        // Nothing if the connection was lost, which must not dismiss it.
        let Some(chosen) = response else {
            return;
        };
        glib::MainContext::default().invoke(move || {
            // Closing also ends up here when it was dismissed from the widget.
            // By then it may be ringing again.
            if is_current(source, since_ms) {
                on_response(chosen);
            }
        });
    });
}

/// Starts or stops the sound, and closes notifications that are no longer
/// needed.
pub(crate) fn sync_ringing(state: &TimersState) {
    let ringing = state.ringing_tool().is_some();
    SOUND.with_borrow_mut(|sound| {
        if !ringing {
            *sound = None;
        } else if sound.is_none() {
            *sound = Some(okshell_sounds::play_alarm());
        }
    });

    let alarm = state.alarms.ringing.as_ref().map(|r| r.since_ms);
    // The timer's stays up after the sound has stopped.
    let timer = match state.timer.status {
        TimerStatus::Finished { ended_at_ms, .. } => Some(ended_at_ms),
        _ => None,
    };
    let outdated: Vec<Alert> = ALERTS.with_borrow_mut(|alerts| {
        alerts
            .extract_if(.., |alert| {
                let current = match alert.source {
                    Source::Alarm => alarm,
                    Source::Timer => timer,
                };
                current != Some(alert.since_ms)
            })
            .collect()
    });
    for id in outdated.iter().filter_map(|alert| alert.notification_id) {
        close_notification(id);
    }
}

/// Dismisses alerts from before the shell restarted. Nothing listens to their
/// buttons anymore, and a timer that is still ringing gets a new one.
pub(crate) fn clear_leftover_alerts() {
    for notification in notification_service().notifications.get() {
        let app_name = notification.app_name.get();
        if is_alert(app_name.as_deref(), notification.expire_timeout.get()) {
            notification.dismiss();
        }
    }
}

/// Whether a notification is from [`show_alert`]. No other OkShell notification
/// stays up forever.
fn is_alert(app_name: Option<&str>, expire_timeout: Option<u32>) -> bool {
    app_name == Some(APP_NAME) && expire_timeout == Some(0)
}

fn notification_shown(source: Source, since_ms: i64, id: u32) {
    let still_needed = ALERTS.with_borrow_mut(|alerts| {
        let alert = alerts
            .iter_mut()
            .find(|a| a.source == source && a.since_ms == since_ms);
        alert.map(|a| a.notification_id = Some(id)).is_some()
    });
    if !still_needed {
        close_notification(id);
    }
}

fn close_notification(id: u32) {
    let notifications = notification_service().notifications.get();
    if let Some(notification) = notifications.iter().find(|n| n.id == id) {
        notification.dismiss();
    }
}

fn is_current(source: Source, since_ms: i64) -> bool {
    ALERTS.with_borrow(|alerts| {
        alerts
            .iter()
            .any(|a| a.source == source && a.since_ms == since_ms)
    })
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
            .appname(APP_NAME)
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

    #[test]
    fn only_never_expiring_okshell_notifications_are_alerts() {
        assert!(is_alert(Some(APP_NAME), Some(0)));
        assert!(!is_alert(Some(APP_NAME), None));
        assert!(!is_alert(Some("KClock"), Some(0)));
        assert!(!is_alert(None, Some(0)));
    }
}
