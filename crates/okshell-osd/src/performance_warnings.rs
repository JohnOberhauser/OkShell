//! A notification for when the computer can't run at full speed, e.g. because
//! it's too hot.

use crate::warning::{self, Shown};
use gtk4::glib;
use notify_rust::Notification;
use okshell_i18n::t;
use okshell_utils::power_profile::get_power_profile_icon;
use std::cell::RefCell;
use std::time::{Duration, Instant};
use wayle_power_profiles::types::profile::{PerformanceDegradationReason as Reason, PowerProfile};

/// How long it has to last, since heat can come and go within seconds.
const DELAY: Duration = Duration::from_secs(10);
/// How long to stay quiet about a reason after warning about it.
const REPEAT_AFTER: Duration = Duration::from_secs(30 * 60);

thread_local! {
    static SHOWN: RefCell<Shown> = RefCell::default();
}

#[derive(Debug, Default)]
pub(crate) struct PerformanceWarnings {
    state: State,
    delay: Option<glib::SourceId>,
}

impl PerformanceWarnings {
    /// `on_delay_over` should call [`Self::delay_over`].
    pub(crate) fn update(
        &mut self,
        profile: PowerProfile,
        reason: Reason,
        on_delay_over: impl FnOnce() + 'static,
    ) {
        if !self.state.set(profile, reason) {
            return;
        }
        if let Some(delay) = self.delay.take() {
            delay.remove();
        }
        warning::clear(&SHOWN);
        if self.state.reason.is_some() {
            self.delay = Some(glib::timeout_add_local_once(DELAY, on_delay_over));
        }
    }

    pub(crate) fn delay_over(&mut self) {
        self.delay = None;
        if let Some(reason) = self.state.warn(Instant::now()) {
            show(reason);
        }
    }
}

#[derive(Debug, Default)]
struct State {
    /// Why it's slowed down right now.
    reason: Option<Reason>,
    /// When each reason was last warned about.
    warned: Vec<(Reason, Instant)>,
}

impl State {
    /// Whether this changed anything.
    fn set(&mut self, profile: PowerProfile, reason: Reason) -> bool {
        // It's about the performance profile, but can be set with others too.
        let applies = profile == PowerProfile::Performance && reason != Reason::None;
        let reason = applies.then_some(reason);
        std::mem::replace(&mut self.reason, reason) != reason
    }

    /// The reason to warn about now, if it wasn't just recently.
    fn warn(&mut self, now: Instant) -> Option<Reason> {
        let reason = self.reason?;
        self.warned
            .retain(|(_, at)| now.duration_since(*at) < REPEAT_AFTER);
        if self.warned.iter().any(|(warned, _)| *warned == reason) {
            return None;
        }
        self.warned.push((reason, now));
        Some(reason)
    }
}

fn show(reason: Reason) {
    warning::show(&SHOWN, move || {
        let body = match reason {
            Reason::HighOperatingTemperature => t!("performance-reduced-heat"),
            Reason::LapDetected => t!("performance-reduced-lap"),
            Reason::None | Reason::Unknown => String::new(),
        };
        Notification::new()
            .summary(&t!("performance-reduced"))
            .body(&body)
            .icon(get_power_profile_icon(&PowerProfile::Performance))
            .finalize()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use PowerProfile::{Balanced, Performance};
    use Reason::{HighOperatingTemperature as Heat, LapDetected as Lap};

    #[test]
    fn only_the_performance_profile_counts() {
        let mut state = State::default();
        assert!(!state.set(Balanced, Heat));
        assert_eq!(state.warn(Instant::now()), None);
        assert!(state.set(Performance, Heat));
        assert_eq!(state.warn(Instant::now()), Some(Heat));
        assert!(state.set(Balanced, Heat));
    }

    #[test]
    fn the_same_reason_again_is_not_a_change() {
        let mut state = State::default();
        assert!(!state.set(Performance, Reason::None));
        assert!(state.set(Performance, Heat));
        assert!(!state.set(Performance, Heat));
        assert!(state.set(Performance, Lap));
        assert!(state.set(Performance, Reason::None));
    }

    #[test]
    fn stays_quiet_about_a_reason_for_a_while() {
        let start = Instant::now();
        let mut state = State::default();
        state.set(Performance, Heat);
        assert_eq!(state.warn(start), Some(Heat));

        state.set(Performance, Reason::None);
        assert_eq!(state.warn(start), None);
        state.set(Performance, Heat);
        let soon = start + REPEAT_AFTER / 2;
        assert_eq!(state.warn(soon), None);

        // Another reason is news.
        state.set(Performance, Lap);
        assert_eq!(state.warn(soon), Some(Lap));

        state.set(Performance, Heat);
        assert_eq!(state.warn(start + REPEAT_AFTER), Some(Heat));
    }
}
