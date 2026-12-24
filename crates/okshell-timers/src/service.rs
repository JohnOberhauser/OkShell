use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

use reactive_graph::signal::ArcRwSignal;
use reactive_graph::traits::{GetUntracked, Update, WithUntracked};
use relm4::gtk::glib;
use tracing::{error, warn};

use crate::alarm::AlarmTime;
use crate::alerts;
use crate::pomodoro::PomodoroSettings;
use crate::state::{ClockTool, TimersState};

/// How often a countdown is checked. Polling the wall clock, instead of one
/// timeout for the end time, also catches suspend/resume and clock changes.
const COUNTDOWN_CHECK_INTERVAL: Duration = Duration::from_millis(200);
/// The same when only waiting for an alarm.
const ALARM_CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// Something that came due longer ago than this did so while the computer was
/// suspended or the shell was closed.
const MISSED_AFTER_MS: i64 = 60_000;

static STATE: LazyLock<ArcRwSignal<TimersState>> =
    LazyLock::new(|| ArcRwSignal::new(load().unwrap_or_default()));

thread_local! {
    static CHECK: RefCell<Option<glib::SourceId>> = const { RefCell::new(None) };
}

pub fn timers_state() -> ArcRwSignal<TimersState> {
    STATE.clone()
}

/// Picks up what was running when the shell last closed. Call once at
/// startup, on the GTK main thread like everything else in this module.
pub fn start() {
    alerts::clear_leftover_alerts();
    STATE.with_untracked(|s| {
        alerts::sync_ringing(s);
        // It was ringing when the shell closed.
        if s.timer.is_ringing() {
            alerts::timer_ringing(&s.timer);
        }
    });
    schedule_check();
}

pub fn start_timer(duration_ms: i64) {
    change(|s| s.timer.start(duration_ms, now_ms()));
}

pub fn pause_timer() {
    change(|s| s.timer.pause(now_ms()));
}

pub fn resume_timer() {
    change(|s| s.timer.resume(now_ms()));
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

pub fn add_alarm(time: AlarmTime) {
    change(|s| s.alarms.add(time, now_ms()));
}

pub fn set_alarm_time(id: u64, time: AlarmTime) {
    change(|s| s.alarms.set_time(id, time, now_ms()));
}

pub fn set_alarm_enabled(id: u64, enabled: bool) {
    change(|s| s.alarms.set_enabled(id, enabled, now_ms()));
}

pub fn delete_alarm(id: u64) {
    change(|s| s.alarms.delete(id));
}

pub fn dismiss_alarm() {
    change(|s| s.alarms.dismiss());
}

pub fn snooze_alarm() {
    change(|s| s.alarms.snooze(now_ms()));
}

/// Starts the phase that is up next.
pub fn start_pomodoro(settings: PomodoroSettings) {
    change(|s| s.pomodoro.start(settings, now_ms()));
}

pub fn pause_pomodoro() {
    change(|s| s.pomodoro.timer.pause(now_ms()));
}

pub fn resume_pomodoro() {
    change(|s| s.pomodoro.timer.resume(now_ms()));
}

pub fn skip_pomodoro_phase(settings: PomodoroSettings) {
    change(|s| s.pomodoro.skip(settings, now_ms()));
}

pub fn reset_pomodoro() {
    change(|s| s.pomodoro.reset());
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
    STATE.with_untracked(|s| alerts::sync_ringing(s));
    schedule_check();
}

/// How long until the state has to be checked again, or `None` while nothing
/// can come due.
fn check_interval(state: &TimersState) -> Option<Duration> {
    let counting = state.timer.is_running()
        || state.pomodoro.timer.is_running()
        || state.ringing_tool().is_some();
    if counting {
        Some(COUNTDOWN_CHECK_INTERVAL)
    } else if state.alarms.list.iter().any(|a| a.is_on()) {
        Some(ALARM_CHECK_INTERVAL)
    } else {
        None
    }
}

fn schedule_check() {
    let interval = STATE.with_untracked(check_interval);
    CHECK.with_borrow_mut(|check| {
        if let Some(id) = check.take() {
            id.remove();
        }
        *check = interval.map(|interval| {
            glib::timeout_add_local_once(interval, || {
                // This one has fired, so it must not be removed anymore.
                CHECK.take();
                check_due();
                schedule_check();
            })
        });
    });
}

fn check_due() {
    let now = now_ms();
    let before = STATE.get_untracked();
    let mut state = before.clone();

    let timer = state.timer.advance(now, MISSED_AFTER_MS);
    let phase = state.pomodoro.advance(now);
    let alarms = state
        .alarms
        .advance(now, &glib::TimeZone::local(), MISSED_AFTER_MS);

    // Only when needed: a change notifies every widget and saves.
    if state != before {
        change(|s| *s = state.clone());
    }

    if timer.is_some() {
        if state.timer.is_ringing() {
            alerts::timer_ringing(&state.timer);
        } else {
            alerts::timer_missed();
        }
    }
    if let Some(late_ms) = phase {
        alerts::pomodoro_phase_started(state.pomodoro.phase, late_ms > MISSED_AFTER_MS);
    }
    for time in alarms.missed {
        alerts::alarm_missed(time);
    }
    if alarms.started_ringing {
        alerts::alarm_ringing(&state.alarms);
    }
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
