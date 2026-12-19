use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use tokio::sync::watch;

use crate::{GammaState, clamp_temp, wayland::GammaManager};

const TRANSITION_MS: u64 = 500;
/// Interval between ramp updates — ~60fps.
const STEP_MS: u64 = 16;
/// Number of steps over the full transition.
const STEPS: u64 = TRANSITION_MS / STEP_MS;

#[derive(Clone)]
pub struct GammaService {
    inner: Arc<Inner>,
}

struct Inner {
    tx: watch::Sender<GammaState>,
}

impl GammaService {
    pub fn start(initial: GammaState) -> Result<Self> {
        let (tx, rx) = watch::channel(initial);

        std::thread::Builder::new()
            .name("okshell-gamma".into())
            .spawn(move || {
                if let Err(e) = run_wayland_thread(rx) {
                    eprintln!("okshell-gamma: wayland thread exited: {e:#}");
                }
            })?;

        Ok(Self {
            inner: Arc::new(Inner { tx }),
        })
    }

    pub fn state(&self) -> GammaState {
        self.inner.tx.borrow().clone()
    }

    pub fn enabled(&self) -> bool {
        self.inner.tx.borrow().enabled
    }

    pub fn default_temp(&self) -> u32 {
        self.inner.tx.borrow().default_temp
    }

    pub fn night_temp(&self) -> u32 {
        self.inner.tx.borrow().night_temp
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.inner
            .tx
            .send_if_modified(|s| replace(&mut s.enabled, enabled));
    }

    pub fn set_default_temp(&self, temp_k: u32) {
        let clamped = clamp_temp(temp_k);
        self.inner
            .tx
            .send_if_modified(|s| replace(&mut s.default_temp, clamped));
    }

    pub fn set_night_temp(&self, temp_k: u32) {
        let clamped = clamp_temp(temp_k);
        self.inner
            .tx
            .send_if_modified(|s| replace(&mut s.night_temp, clamped));
    }

    // ── Observation ───────────────────────────────────────────────────────────

    /// Subscribe to state changes.
    ///
    /// The returned receiver yields whenever `enabled`, `default_temp` or
    /// `night_temp` changes.
    /// Use `receiver.changed().await` in async contexts.
    ///
    /// # GTK / Relm4 usage
    ///
    /// ```no_run
    /// # use okshell_gamma::gamma_service;
    /// # use relm4::gtk::glib;
    /// let mut rx = gamma_service().subscribe();
    /// glib::spawn_future_local(async move {
    ///     while rx.changed().await.is_ok() {
    ///         let state = rx.borrow_and_update().clone();
    ///         // update your toggle / slider here
    ///     }
    /// });
    /// ```
    pub fn subscribe(&self) -> watch::Receiver<GammaState> {
        self.inner.tx.subscribe()
    }
}

/// How long to wait before asking again for a gamma control the compositor
/// gave up (e.g. while an output is off, or another client holds it).
const RETRY_INTERVAL: Duration = Duration::from_secs(5);

fn run_wayland_thread(rx: watch::Receiver<GammaState>) -> Result<()> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(run(rx))
}

enum Wake {
    StateChanged,
    WaylandEvents,
    RetryFailed,
}

async fn run(mut rx: watch::Receiver<GammaState>) -> Result<()> {
    let mut mgr = GammaManager::connect()?;

    // The temperature currently applied to the compositor.
    let mut current_temp = rx.borrow_and_update().target_temp();
    mgr.apply_temp(current_temp)?;
    mgr.take_needs_apply();

    loop {
        // Keep reading compositor events while waiting for a state change, so
        // outputs that come, go or lose their gamma control are noticed.
        let retry = mgr.has_failed_outputs();
        let wake = tokio::select! {
            changed = rx.changed() => match changed {
                Ok(()) => Wake::StateChanged,
                Err(_) => break, // sender dropped — shut down
            },
            dispatched = mgr.dispatch_events() => {
                dispatched?;
                Wake::WaylandEvents
            }
            _ = tokio::time::sleep(RETRY_INTERVAL), if retry => Wake::RetryFailed,
        };

        match wake {
            Wake::StateChanged => {
                current_temp = transition(&mut mgr, &mut rx, current_temp).await;
            }
            Wake::WaylandEvents => {}
            Wake::RetryFailed => mgr.retry_failed()?,
        }

        // A new or recovered output starts at the compositor's default ramp.
        if mgr.take_needs_apply()
            && let Err(e) = mgr.apply_temp(current_temp)
        {
            eprintln!("okshell-gamma: apply failed: {e:#}");
        }
    }

    Ok(())
}

/// Steps from `current_temp` toward the target, 16ms per step, and returns
/// the temperature it ended on. Restarts toward the new target if the state
/// changes midway.
async fn transition(
    mgr: &mut GammaManager,
    rx: &mut watch::Receiver<GammaState>,
    mut current_temp: u32,
) -> u32 {
    loop {
        let target = rx.borrow_and_update().target_temp();

        if current_temp == target {
            // Already there, nothing to do.
            return current_temp;
        }

        for step in 1..=STEPS {
            let t = step as f64 / STEPS as f64;
            let interpolated = lerp(current_temp, target, t);
            if let Err(e) = mgr.apply_temp(interpolated) {
                eprintln!("okshell-gamma: apply failed: {e:#}");
            }
            current_temp = interpolated;

            tokio::time::sleep(Duration::from_millis(STEP_MS)).await;
            if rx.has_changed().unwrap_or(false) {
                break;
            }
        }

        // If no new change arrived, we're done.
        if !rx.has_changed().unwrap_or(false) {
            // Snap to exact target to avoid any rounding drift.
            if current_temp != target {
                let _ = mgr.apply_temp(target);
                current_temp = target;
            }
            return current_temp;
        }
    }
}

/// Sets `*field` to `value`, returning whether it changed.
fn replace<T: PartialEq>(field: &mut T, value: T) -> bool {
    if *field == value {
        return false;
    }
    *field = value;
    true
}

/// Linear interpolation between two Kelvin values.
fn lerp(from: u32, to: u32, t: f64) -> u32 {
    (from as f64 + (to as f64 - from as f64) * t).round() as u32
}
