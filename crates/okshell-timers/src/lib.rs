//! Timer, stopwatch, alarm and pomodoro state, shared by every clock tools
//! widget.
//!
//! The state lives here rather than in the widgets because the same widget can
//! be in several menus (one per monitor), and a running timer has to outlive
//! the menu it was started from.

mod alarm;
mod alerts;
mod pomodoro;
mod service;
mod state;

pub use alarm::{Alarm, AlarmTime, Alarms, Ringing, SNOOZE_MINUTES};
pub use alerts::format_alarm_time;
pub use pomodoro::{Pomodoro, PomodoroPhase, PomodoroSettings};
pub use service::{
    add_alarm, delete_alarm, dismiss_alarm, now_ms, pause_pomodoro, pause_stopwatch, pause_timer,
    record_lap, reset_pomodoro, reset_stopwatch, reset_timer, resume_pomodoro, resume_timer,
    set_alarm_enabled, set_alarm_time, set_last_tool, skip_pomodoro_phase, snooze_alarm, start,
    start_pomodoro, start_stopwatch, start_timer, timers_state,
};
pub use state::{ClockTool, MAX_TIMER_MS, Stopwatch, Timer, TimerStatus, TimersState};
