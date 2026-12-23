//! Locks the session when idle, and suspends once it has been locked and idle.
//!
//! Only one idle timer runs at a time: the lock timer while unlocked, and the
//! suspend timer, which starts when the session locks, while locked.

use crate::notifier::{IdleNotifier, Timer};
use crate::{logind, output_power, screensaver};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::idle::{IDLE_MINUTES_MAX, IDLE_MINUTES_MIN, Idle};
use okshell_session::session_lock::session_lock;
use okshell_session::sleep::{SleepAction, lock_and_sleep, lock_for_sleep};
use reactive_graph::effect::Effect;
use reactive_graph::traits::Get;
use relm4::gtk::glib;
use std::sync::LazyLock;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch};
use tracing::{error, info, warn};

static CONFLICT: LazyLock<watch::Sender<bool>> = LazyLock::new(|| watch::Sender::new(false));

/// Whether another program, such as hypridle, is managing idle as well.
pub fn watch_conflict() -> watch::Receiver<bool> {
    CONFLICT.subscribe()
}

#[derive(Debug)]
pub(crate) enum Event {
    ConfigChanged(Idle),
    /// The session was locked or unlocked.
    Locked(bool),
    /// Apps started or stopped blocking idle over D-Bus.
    Blocked(bool),
    /// The timer with this id ran out.
    TimedOut(u64),
    /// Something asked logind to lock the session.
    LockRequested,
    /// The system is about to sleep, and waits for the reply.
    PreparingForSleep(oneshot::Sender<()>),
    Woke,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Lock,
    Suspend,
}

#[derive(Debug, Default)]
struct State {
    config: Idle,
    locked: bool,
    blocked: bool,
    sleeping: bool,
}

impl State {
    /// What to do next when idle, and after how long.
    fn next_action(&self) -> Option<(Action, Duration)> {
        let config = &self.config;
        if !config.enabled || self.blocked || self.sleeping {
            return None;
        }
        let (action, on, minutes) = if self.locked {
            (
                Action::Suspend,
                config.suspend_enabled,
                config.suspend_minutes,
            )
        } else {
            (Action::Lock, config.lock_enabled, config.lock_minutes)
        };
        let minutes = minutes.clamp(IDLE_MINUTES_MIN, IDLE_MINUTES_MAX);
        on.then(|| (action, Duration::from_secs(u64::from(minutes) * 60)))
    }
}

/// Starts following the idle config. Must be called on the GTK main thread,
/// once GTK is initialized.
pub fn start() {
    let (tx, rx) = mpsc::unbounded_channel();

    let events = tx.clone();
    Effect::new(move |_| {
        let _ = events.send(Event::ConfigChanged(config_manager().config().idle().get()));
    });

    let lock = session_lock();
    let events = tx.clone();
    lock.connect_locked(move |_| {
        let _ = events.send(Event::Locked(true));
    });
    let events = tx.clone();
    lock.connect_unlocked(move |_| {
        let _ = events.send(Event::Locked(false));
    });

    let (enabled, enabled_rx) = watch::channel(false);
    let events = tx.clone();
    let on = enabled_rx.clone();
    relm4::spawn(async move {
        if let Err(e) = logind::run(on, events).await {
            error!("cannot follow logind, the session won't be locked before sleep: {e:#}");
        }
    });
    let events = tx.clone();
    relm4::spawn(async move {
        if let Err(e) = screensaver::run(enabled_rx, events, CONFLICT.clone()).await {
            error!("apps cannot block idle: {e:#}");
        }
    });

    glib::spawn_future_local(run(rx, tx, enabled));
}

async fn run(
    mut rx: mpsc::UnboundedReceiver<Event>,
    tx: mpsc::UnboundedSender<Event>,
    enabled: watch::Sender<bool>,
) {
    let mut state = State {
        locked: session_lock().is_locked(),
        ..State::default()
    };
    // Started when first needed, so nothing runs while idle management is off.
    let mut notifier: Option<IdleNotifier> = None;
    let mut timer_id = 0;
    let mut current = None;

    while let Some(event) = rx.recv().await {
        match event {
            Event::ConfigChanged(config) => {
                enabled
                    .send_if_modified(|on| std::mem::replace(on, config.enabled) != config.enabled);
                state.config = config;
            }
            Event::Locked(locked) => state.locked = locked,
            Event::Blocked(blocked) => state.blocked = blocked,
            Event::TimedOut(id) => {
                // One that ran out just as it was replaced doesn't count.
                if id == timer_id
                    && let Some((action, _)) = current
                {
                    info!(?action, "idle");
                    match action {
                        Action::Lock => lock_session(),
                        Action::Suspend => lock_and_sleep(SleepAction::Suspend),
                    }
                }
            }
            Event::LockRequested => lock_session(),
            Event::PreparingForSleep(ready) => {
                state.sleeping = true;
                if state.locked {
                    let _ = ready.send(());
                } else {
                    glib::spawn_future_local(async move {
                        if !lock_for_sleep().await {
                            error!("the session couldn't be locked before sleep");
                        }
                        let _ = ready.send(());
                    });
                }
            }
            Event::Woke => {
                state.sleeping = false;
                if state.config.enabled {
                    relm4::spawn_blocking(|| {
                        if let Err(e) = output_power::turn_on_outputs() {
                            warn!("cannot turn on the screens: {e:#}");
                        }
                    });
                }
            }
        }

        let next = state.next_action();
        if next != current {
            current = next;
            timer_id += 1;
            if next.is_some() && notifier.is_none() {
                let events = tx.clone();
                notifier = Some(IdleNotifier::start(move |id| {
                    let _ = events.send(Event::TimedOut(id));
                }));
            }
            if let Some(notifier) = &notifier {
                notifier.set(next.map(|(_, timeout)| Timer {
                    id: timer_id,
                    timeout,
                }));
            }
        }
    }
}

fn lock_session() {
    let lock = session_lock();
    if !lock.is_locked() {
        lock.lock();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State {
            config: Idle {
                enabled: true,
                lock_enabled: true,
                lock_minutes: 10,
                suspend_enabled: true,
                suspend_minutes: 1,
            },
            ..State::default()
        }
    }

    #[test]
    fn locks_then_suspends() {
        let mut state = state();
        assert_eq!(
            state.next_action(),
            Some((Action::Lock, Duration::from_secs(600)))
        );
        state.locked = true;
        assert_eq!(
            state.next_action(),
            Some((Action::Suspend, Duration::from_secs(60)))
        );
    }

    #[test]
    fn each_action_can_be_off() {
        let mut state = state();
        state.config.lock_enabled = false;
        assert_eq!(state.next_action(), None);
        state.locked = true;
        assert!(state.next_action().is_some());
        state.config.suspend_enabled = false;
        assert_eq!(state.next_action(), None);
    }

    #[test]
    fn nothing_happens_while_off_blocked_or_sleeping() {
        for change in [
            (|s: &mut State| s.config.enabled = false) as fn(&mut State),
            |s| s.blocked = true,
            |s| s.sleeping = true,
        ] {
            let mut state = state();
            change(&mut state);
            assert_eq!(state.next_action(), None);
        }
    }

    #[test]
    fn times_are_clamped() {
        let mut state = state();
        state.config.lock_minutes = 0;
        assert_eq!(
            state.next_action(),
            Some((Action::Lock, Duration::from_secs(60)))
        );
    }
}
