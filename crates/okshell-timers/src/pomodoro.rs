use crate::state::{Timer, TimerStatus};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PomodoroPhase {
    #[default]
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PomodoroSettings {
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    /// Focus rounds before the long break.
    pub rounds: u32,
}

impl Default for PomodoroSettings {
    fn default() -> Self {
        Self {
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            rounds: 4,
        }
    }
}

impl PomodoroSettings {
    pub fn duration_ms(&self, phase: PomodoroPhase) -> i64 {
        let minutes = match phase {
            PomodoroPhase::Focus => self.focus_minutes,
            PomodoroPhase::ShortBreak => self.short_break_minutes,
            PomodoroPhase::LongBreak => self.long_break_minutes,
        };
        i64::from(minutes) * 60_000
    }
}

/// Focus rounds with breaks in between. Breaks start by themselves, but the
/// next round waits for the user to be back.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pomodoro {
    /// Taken from the widget whenever a phase is started from it.
    pub settings: PomodoroSettings,
    pub phase: PomodoroPhase,
    /// The current focus round, or the one before the current break. From 1.
    pub round: u32,
    /// Counts down the phase.
    pub timer: Timer,
}

impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            settings: PomodoroSettings::default(),
            phase: PomodoroPhase::default(),
            round: 1,
            timer: Timer::default(),
        }
    }
}

impl Pomodoro {
    /// Whether there is anything to reset.
    pub fn is_started(&self) -> bool {
        self.timer.status != TimerStatus::Idle || self.round > 1
    }

    pub(crate) fn start(&mut self, settings: PomodoroSettings, now_ms: i64) {
        self.settings = settings;
        self.start_phase(now_ms);
    }

    /// Goes on to the next phase and starts it.
    pub(crate) fn skip(&mut self, settings: PomodoroSettings, now_ms: i64) {
        self.settings = settings;
        self.next_phase();
        self.start_phase(now_ms);
    }

    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Ends the phase if its time is up. Returns how long ago that was.
    pub(crate) fn advance(&mut self, now_ms: i64) -> Option<i64> {
        let mut ended = None;
        // Both a round and its break can have ended during suspend.
        while let Some(late_ms) = self.timer.finish_if_due(now_ms) {
            self.next_phase();
            if self.phase != PomodoroPhase::Focus {
                self.start_phase(now_ms - late_ms);
            }
            ended = Some(late_ms);
        }
        ended
    }

    fn start_phase(&mut self, at_ms: i64) {
        self.timer
            .start(self.settings.duration_ms(self.phase), at_ms);
    }

    fn next_phase(&mut self) {
        self.timer.reset();
        self.phase = match self.phase {
            PomodoroPhase::Focus if self.round >= self.settings.rounds => PomodoroPhase::LongBreak,
            PomodoroPhase::Focus => PomodoroPhase::ShortBreak,
            PomodoroPhase::ShortBreak => {
                self.round += 1;
                PomodoroPhase::Focus
            }
            PomodoroPhase::LongBreak => {
                self.round = 1;
                PomodoroPhase::Focus
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: i64 = 60_000;

    fn settings(rounds: u32) -> PomodoroSettings {
        PomodoroSettings {
            rounds,
            ..Default::default()
        }
    }

    #[test]
    fn full_cycle() {
        let mut p = Pomodoro::default();
        let mut now = 0;
        p.start(settings(2), now);
        now += 25 * MINUTE;
        assert_eq!(p.advance(now - 1), None);
        assert_eq!(p.advance(now), Some(0));
        assert_eq!((p.phase, p.round), (PomodoroPhase::ShortBreak, 1));
        assert!(matches!(p.timer.status, TimerStatus::Running { .. }));

        now += 5 * MINUTE;
        p.advance(now);
        assert_eq!((p.phase, p.round), (PomodoroPhase::Focus, 2));
        assert_eq!(p.timer.status, TimerStatus::Idle);

        p.start(settings(2), now);
        now += 25 * MINUTE;
        p.advance(now);
        assert_eq!(p.phase, PomodoroPhase::LongBreak);
        assert_eq!(p.timer.remaining_ms(now), 15 * MINUTE);

        now += 15 * MINUTE;
        p.advance(now);
        assert_eq!((p.phase, p.round), (PomodoroPhase::Focus, 1));
        assert!(!p.is_started());
    }

    #[test]
    fn break_counts_from_the_end_of_the_round() {
        let mut p = Pomodoro::default();
        p.start(settings(4), 0);
        assert_eq!(p.advance(27 * MINUTE), Some(2 * MINUTE));
        assert_eq!(p.timer.remaining_ms(27 * MINUTE), 3 * MINUTE);

        // Asleep through both the round and the break.
        let mut p = Pomodoro::default();
        p.start(settings(4), 0);
        assert_eq!(p.advance(60 * MINUTE), Some(30 * MINUTE));
        assert_eq!((p.phase, p.round), (PomodoroPhase::Focus, 2));
        assert_eq!(p.timer.status, TimerStatus::Idle);
    }

    #[test]
    fn skipping_starts_the_next_phase() {
        let mut p = Pomodoro::default();
        p.start(settings(4), 0);
        p.skip(settings(4), 10);
        assert_eq!(p.phase, PomodoroPhase::ShortBreak);
        p.skip(settings(4), 20);
        assert_eq!((p.phase, p.round), (PomodoroPhase::Focus, 2));
        assert_eq!(p.timer.remaining_ms(20), 25 * MINUTE);
    }
}
