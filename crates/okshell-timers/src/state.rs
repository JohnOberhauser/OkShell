//! The state itself, with every operation taking the current time as an
//! argument.
//!
//! Running tools store wall clock times (Unix milliseconds) instead of a
//! counter, so they stay right across suspend and shell restarts.

use crate::alarm::{Alarms, RING_LIMIT_MS};
use crate::pomodoro::Pomodoro;
use serde::{Deserialize, Serialize};

/// 99:59:59, the most the timer page can show.
pub const MAX_TIMER_MS: i64 = (99 * 3600 + 59 * 60 + 59) * 1000;
const MIN_TIMER_MS: i64 = 1000;
const DEFAULT_TIMER_MS: i64 = 5 * 60 * 1000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClockTool {
    #[default]
    Clock,
    Alarm,
    Timer,
    Stopwatch,
    Pomodoro,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimersState {
    pub timer: Timer,
    pub stopwatch: Stopwatch,
    pub alarms: Alarms,
    pub pomodoro: Pomodoro,
    /// The tool the user last switched to.
    pub last_tool: ClockTool,
}

impl TimersState {
    /// Whether something is going on with the tool. For alarms that is ringing
    /// or being snoozed, not just being set. A timer that ended counts until it
    /// is dismissed.
    pub fn is_running(&self, tool: ClockTool) -> bool {
        match tool {
            ClockTool::Clock => false,
            ClockTool::Alarm => self.alarms.is_active(),
            ClockTool::Timer => self.timer.is_running() || self.timer.is_finished(),
            ClockTool::Stopwatch => self.stopwatch.is_running(),
            ClockTool::Pomodoro => self.pomodoro.timer.is_running(),
        }
    }

    pub fn ringing_tool(&self) -> Option<ClockTool> {
        if self.alarms.ringing.is_some() {
            Some(ClockTool::Alarm)
        } else if self.timer.is_ringing() {
            Some(ClockTool::Timer)
        } else {
            None
        }
    }

    /// The tool to show when a menu opens: a ringing one, or else a running
    /// tool if there is any, preferring the last used, otherwise the last used.
    pub fn tool_to_show(&self) -> ClockTool {
        if let Some(tool) = self.ringing_tool() {
            return tool;
        }
        [
            self.last_tool,
            ClockTool::Timer,
            ClockTool::Pomodoro,
            ClockTool::Stopwatch,
            ClockTool::Alarm,
        ]
        .into_iter()
        .find(|tool| self.is_running(*tool))
        .unwrap_or(self.last_tool)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimerStatus {
    #[default]
    Idle,
    Running {
        ends_at_ms: i64,
    },
    Paused {
        remaining_ms: i64,
    },
    /// Ran out and not dismissed yet.
    Finished {
        ended_at_ms: i64,
        ringing: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timer {
    /// The full length. Kept when the timer ends, so it can be run again.
    pub duration_ms: i64,
    pub status: TimerStatus,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            duration_ms: DEFAULT_TIMER_MS,
            status: TimerStatus::Idle,
        }
    }
}

impl Timer {
    pub fn is_running(&self) -> bool {
        matches!(self.status, TimerStatus::Running { .. })
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.status, TimerStatus::Finished { .. })
    }

    pub fn is_ringing(&self) -> bool {
        matches!(self.status, TimerStatus::Finished { ringing: true, .. })
    }

    pub(crate) fn start(&mut self, duration_ms: i64, now_ms: i64) {
        self.duration_ms = duration_ms.clamp(MIN_TIMER_MS, MAX_TIMER_MS);
        self.status = TimerStatus::Running {
            ends_at_ms: now_ms + self.duration_ms,
        };
    }

    pub(crate) fn pause(&mut self, now_ms: i64) {
        if let TimerStatus::Running { .. } = self.status {
            self.status = TimerStatus::Paused {
                remaining_ms: self.remaining_ms(now_ms),
            };
        }
    }

    pub(crate) fn resume(&mut self, now_ms: i64) {
        if let TimerStatus::Paused { remaining_ms } = self.status {
            self.status = TimerStatus::Running {
                ends_at_ms: now_ms + remaining_ms,
            };
        }
    }

    pub(crate) fn reset(&mut self) {
        self.status = TimerStatus::Idle;
    }

    /// Ends the timer if its time is up. Returns how long ago that was.
    pub(crate) fn finish_if_due(&mut self, now_ms: i64) -> Option<i64> {
        match self.status {
            TimerStatus::Running { ends_at_ms } if ends_at_ms <= now_ms => {
                self.status = TimerStatus::Finished {
                    ended_at_ms: ends_at_ms,
                    ringing: false,
                };
                Some(now_ms - ends_at_ms)
            }
            _ => None,
        }
    }

    /// Ends the timer if its time is up, and rings unless that was more than
    /// `missed_after_ms` ago. Returns how long ago it ended when it just did.
    pub(crate) fn advance(&mut self, now_ms: i64, missed_after_ms: i64) -> Option<i64> {
        let ended = self.finish_if_due(now_ms);
        if let TimerStatus::Finished {
            ended_at_ms,
            ringing,
        } = &mut self.status
        {
            match ended {
                Some(late_ms) => *ringing = late_ms <= missed_after_ms,
                None => *ringing &= now_ms - *ended_at_ms < RING_LIMIT_MS,
            }
        }
        ended
    }

    /// How long ago it ended, while it has not been dismissed.
    pub fn overdue_ms(&self, now_ms: i64) -> i64 {
        match self.status {
            TimerStatus::Finished { ended_at_ms, .. } => (now_ms - ended_at_ms).max(0),
            _ => 0,
        }
    }

    pub fn remaining_ms(&self, now_ms: i64) -> i64 {
        let remaining = match self.status {
            TimerStatus::Idle => self.duration_ms,
            TimerStatus::Running { ends_at_ms } => ends_at_ms - now_ms,
            TimerStatus::Paused { remaining_ms } => remaining_ms,
            TimerStatus::Finished { .. } => 0,
        };
        // The clock can be set back while the timer runs.
        remaining.clamp(0, self.duration_ms.max(0))
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stopwatch {
    /// Time counted before the current run.
    pub banked_ms: i64,
    /// When the current run started, or `None` while stopped.
    pub running_since_ms: Option<i64>,
    /// Total elapsed time at each lap, oldest first.
    pub laps_ms: Vec<i64>,
}

impl Stopwatch {
    pub fn is_running(&self) -> bool {
        self.running_since_ms.is_some()
    }

    pub fn elapsed_ms(&self, now_ms: i64) -> i64 {
        let current = self
            .running_since_ms
            .map_or(0, |since| (now_ms - since).max(0));
        self.banked_ms + current
    }

    pub(crate) fn start(&mut self, now_ms: i64) {
        if self.running_since_ms.is_none() {
            self.running_since_ms = Some(now_ms);
        }
    }

    pub(crate) fn pause(&mut self, now_ms: i64) {
        self.banked_ms = self.elapsed_ms(now_ms);
        self.running_since_ms = None;
    }

    pub(crate) fn lap(&mut self, now_ms: i64) {
        if self.is_running() {
            self.laps_ms.push(self.elapsed_ms(now_ms));
        }
    }

    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_keeps_its_remaining_time_while_paused() {
        let mut timer = Timer::default();
        timer.start(60_000, 1_000);
        assert_eq!(timer.remaining_ms(11_000), 50_000);
        timer.pause(11_000);
        assert_eq!(timer.remaining_ms(500_000), 50_000);
        timer.resume(500_000);
        assert_eq!(timer.remaining_ms(510_000), 40_000);
    }

    #[test]
    fn timer_finishes_once_and_keeps_its_duration() {
        let mut timer = Timer::default();
        timer.start(60_000, 0);
        assert_eq!(timer.finish_if_due(59_999), None);
        assert_eq!(timer.finish_if_due(61_000), Some(1_000));
        assert_eq!(timer.finish_if_due(62_000), None);
        assert!(timer.is_finished());
        assert_eq!(timer.duration_ms, 60_000);
        timer.reset();
        assert_eq!(timer.status, TimerStatus::Idle);
    }

    #[test]
    fn finished_timer_rings_until_the_limit_but_stays_finished() {
        let mut timer = Timer::default();
        timer.start(60_000, 0);
        assert_eq!(timer.advance(60_100, 60_000), Some(100));
        assert!(timer.is_ringing());
        assert_eq!(timer.advance(60_000 + RING_LIMIT_MS - 1, 60_000), None);
        assert!(timer.is_ringing());
        assert_eq!(timer.advance(60_000 + RING_LIMIT_MS, 60_000), None);
        assert!(!timer.is_ringing() && timer.is_finished());
        assert_eq!(timer.overdue_ms(1_060_000), 1_000_000);
    }

    #[test]
    fn missed_timer_does_not_ring() {
        let mut timer = Timer::default();
        timer.start(60_000, 0);
        assert_eq!(timer.advance(200_000, 60_000), Some(140_000));
        assert!(timer.is_finished() && !timer.is_ringing());
        assert_eq!(timer.advance(201_000, 60_000), None);
        assert!(!timer.is_ringing());
    }

    #[test]
    fn ringing_tool_is_shown_first() {
        let mut state = TimersState {
            last_tool: ClockTool::Stopwatch,
            ..Default::default()
        };
        state.stopwatch.start(0);
        state.timer.start(1_000, 0);
        assert_eq!(state.tool_to_show(), ClockTool::Stopwatch);
        state.timer.advance(1_000, 60_000);
        assert_eq!(state.tool_to_show(), ClockTool::Timer);
    }

    #[test]
    fn paused_timer_never_finishes() {
        let mut timer = Timer::default();
        timer.start(60_000, 0);
        timer.pause(10_000);
        assert_eq!(timer.finish_if_due(1_000_000), None);
    }

    #[test]
    fn timer_length_is_limited() {
        let mut timer = Timer::default();
        timer.start(0, 0);
        assert_eq!(timer.duration_ms, MIN_TIMER_MS);
        timer.start(i64::MAX, 0);
        assert_eq!(timer.duration_ms, MAX_TIMER_MS);
    }

    #[test]
    fn stopwatch_adds_up_runs() {
        let mut stopwatch = Stopwatch::default();
        stopwatch.start(1_000);
        stopwatch.pause(4_000);
        assert_eq!(stopwatch.elapsed_ms(100_000), 3_000);
        stopwatch.start(100_000);
        // Starting again while running must not restart the run.
        stopwatch.start(101_000);
        stopwatch.lap(102_000);
        assert_eq!(stopwatch.laps_ms, [5_000]);
        stopwatch.pause(103_000);
        stopwatch.lap(104_000);
        assert_eq!(stopwatch.laps_ms, [5_000]);
        stopwatch.reset();
        assert_eq!(stopwatch, Stopwatch::default());
    }

    #[test]
    fn clock_set_back_does_not_go_negative() {
        let mut stopwatch = Stopwatch::default();
        stopwatch.start(10_000);
        assert_eq!(stopwatch.elapsed_ms(5_000), 0);
        let mut timer = Timer::default();
        timer.start(60_000, 10_000);
        assert_eq!(timer.remaining_ms(0), 60_000);
    }

    #[test]
    fn shows_a_running_tool_first() {
        let mut state = TimersState::default();
        assert_eq!(state.tool_to_show(), ClockTool::Clock);
        state.stopwatch.start(0);
        assert_eq!(state.tool_to_show(), ClockTool::Stopwatch);
        state.timer.start(60_000, 0);
        assert_eq!(state.tool_to_show(), ClockTool::Timer);
        state.last_tool = ClockTool::Stopwatch;
        assert_eq!(state.tool_to_show(), ClockTool::Stopwatch);
    }

    #[test]
    fn state_survives_a_round_trip() {
        let mut state = TimersState::default();
        state.timer.start(60_000, 5);
        state.stopwatch.start(5);
        state.stopwatch.lap(10);
        let json = serde_json::to_string(&state).unwrap();
        assert_eq!(serde_json::from_str::<TimersState>(&json).unwrap(), state);
        // Fields missing from an older file get their defaults.
        assert_eq!(
            serde_json::from_str::<TimersState>("{}").unwrap(),
            TimersState::default()
        );
    }
}
