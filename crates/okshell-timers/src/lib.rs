//! Timer and stopwatch state, shared by every clock tools widget.
//!
//! The state lives here rather than in the widgets because the same widget can
//! be in several menus (one per monitor), and a running timer has to outlive
//! the menu it was started from.

mod service;
mod state;

pub use service::{
    now_ms, pause_stopwatch, pause_timer, record_lap, reset_stopwatch, reset_timer, resume_timer,
    set_last_tool, start, start_stopwatch, start_timer, timers_state,
};
pub use state::{ClockTool, MAX_TIMER_MS, Stopwatch, Timer, TimerStatus, TimersState};
