use std::cell::Cell;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

use notify_rust::Notification;
use okshell_i18n::t;
use reactive_graph::signal::ArcRwSignal;
use reactive_graph::traits::{GetUntracked, Update, WithUntracked};
use relm4::gtk::glib;
use tracing::{error, warn};

use crate::state::{ClockTool, TimersState};

/// How often a running timer is checked. Polling the wall clock, instead of
/// one timeout for the end time, also catches suspend/resume.
const CHECK_INTERVAL: Duration = Duration::from_millis(200);

/// A timer that ended longer ago than this ran out while the computer was
/// suspended or the shell was closed.
const MISSED_AFTER_MS: i64 = 60_000;

static STATE: LazyLock<ArcRwSignal<TimersState>> =
    LazyLock::new(|| ArcRwSignal::new(load().unwrap_or_default()));

thread_local! {
    static CHECKING: Cell<bool> = const { Cell::new(false) };
}

pub fn timers_state() -> ArcRwSignal<TimersState> {
    STATE.clone()
}

/// Picks up a timer that was running when the shell last closed. Call once at
/// startup, on the GTK main thread like everything else in this module.
pub fn start() {
    ensure_checking();
}

pub fn start_timer(duration_ms: i64) {
    change(|s| s.timer.start(duration_ms, now_ms()));
    ensure_checking();
}

pub fn pause_timer() {
    change(|s| s.timer.pause(now_ms()));
}

pub fn resume_timer() {
    change(|s| s.timer.resume(now_ms()));
    ensure_checking();
}

pub fn reset_timer() {
    change(|s| s.timer.reset());
}

pub fn start_stopwatch() {
    change(|s| s.stopwatch.start(now_ms()));
}

pub fn pause_stopwatch() {
    change(|s| s.stopwatch.pause(now_ms()));
}

pub fn record_lap() {
    change(|s| s.stopwatch.lap(now_ms()));
}

pub fn reset_stopwatch() {
    change(|s| s.stopwatch.reset());
}

pub fn set_last_tool(tool: ClockTool) {
    change(|s| s.last_tool = tool);
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn change(f: impl FnOnce(&mut TimersState)) {
    STATE.update(f);
    if let Err(e) = save(&STATE.get_untracked()) {
        error!("Failed to save timers: {e}");
    }
}

/// Checks the timer until it is no longer running.
fn ensure_checking() {
    let running = || STATE.with_untracked(|s| s.is_running(ClockTool::Timer));
    if !running() || CHECKING.replace(true) {
        return;
    }
    glib::timeout_add_local(CHECK_INTERVAL, move || {
        let now = now_ms();
        // Look before changing: a change notifies every widget and saves.
        let due = STATE.with_untracked(|s| s.timer.clone().finish_if_due(now));
        if let Some(late_ms) = due {
            change(|s| {
                s.timer.finish_if_due(now);
            });
            alert_timer_finished(late_ms > MISSED_AFTER_MS);
        }
        if running() {
            glib::ControlFlow::Continue
        } else {
            CHECKING.set(false);
            glib::ControlFlow::Break
        }
    });
}

fn alert_timer_finished(missed: bool) {
    if !missed {
        okshell_sounds::play_timer();
    }
    let body = if missed {
        t!("timer-finished-missed")
    } else {
        String::new()
    };
    // Showing blocks on D-Bus, and the notification server is this process.
    std::thread::spawn(move || {
        if let Err(e) = Notification::new()
            .summary(&t!("timer-finished"))
            .body(&body)
            .appname("okshell")
            .show()
        {
            error!("Failed to show the timer notification: {e}");
        }
    });
}

fn state_path() -> PathBuf {
    glib::user_cache_dir().join("okshell").join("timers.json")
}

fn load() -> Option<TimersState> {
    let bytes = fs::read(state_path()).ok()?;
    serde_json::from_slice(&bytes)
        .inspect_err(|e| warn!("Ignoring unreadable timers file: {e}"))
        .ok()
}

fn save(state: &TimersState) -> io::Result<()> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, serde_json::to_vec(state)?)
}
