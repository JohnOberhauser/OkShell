//! Reports when there has been no input for a while, via `ext-idle-notify-v1`.
//!
//! The compositor does the timing and holds it back while a Wayland idle
//! inhibitor is active, including the one in [`crate::inhibitor`].

use anyhow::{Context, Result};
use std::io::ErrorKind;
use std::os::fd::{AsRawFd, RawFd};
use std::thread;
use std::time::Duration;
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use tokio::sync::watch;
use tracing::error;
use wayland_client::backend::WaylandError;
use wayland_client::protocol::{wl_registry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols::ext::idle_notify::v1::client::{
    ext_idle_notification_v1::{self, ExtIdleNotificationV1},
    ext_idle_notifier_v1::ExtIdleNotifierV1,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Timer {
    /// Passed back when the timer runs out. A new id restarts the timer.
    pub id: u64,
    pub timeout: Duration,
}

/// Runs one idle timer at a time, on its own Wayland connection and thread.
pub(crate) struct IdleNotifier {
    timer: watch::Sender<Option<Timer>>,
}

impl IdleNotifier {
    /// `on_idle` is called with the timer's id, on the notifier's thread.
    pub fn start(on_idle: impl Fn(u64) + Send + 'static) -> Self {
        let (timer, rx) = watch::channel(None);
        let spawned = thread::Builder::new()
            .name("okshell-idle-notify".into())
            .spawn(move || {
                if let Err(e) = run_thread(rx, Box::new(on_idle)) {
                    error!("idle detection stopped: {e:#}");
                }
            });
        if let Err(e) = spawned {
            error!(error = %e, "cannot start the idle detection thread");
        }
        Self { timer }
    }

    /// Replaces the current timer. The new one starts counting from now.
    pub fn set(&self, timer: Option<Timer>) {
        self.timer.send_replace(timer);
    }
}

struct AppData {
    notifier: Option<ExtIdleNotifierV1>,
    seat: Option<WlSeat>,
    on_idle: Box<dyn Fn(u64) + Send>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppData {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = event
        {
            match interface.as_str() {
                "ext_idle_notifier_v1" => state.notifier = Some(registry.bind(name, 1, qh, ())),
                "wl_seat" if state.seat.is_none() => {
                    state.seat = Some(registry.bind(name, 1, qh, ()));
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<ExtIdleNotificationV1, u64> for AppData {
    fn event(
        state: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        id: &u64,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_idle_notification_v1::Event::Idled = event {
            (state.on_idle)(*id);
        }
    }
}

delegate_noop!(AppData: ExtIdleNotifierV1);
delegate_noop!(AppData: ignore WlSeat);

fn run_thread(
    timer: watch::Receiver<Option<Timer>>,
    on_idle: Box<dyn Fn(u64) + Send>,
) -> Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?
        .block_on(run(timer, on_idle))
}

async fn run(
    mut timer: watch::Receiver<Option<Timer>>,
    on_idle: Box<dyn Fn(u64) + Send>,
) -> Result<()> {
    let conn = Connection::connect_to_env().context("cannot connect to Wayland")?;
    let mut queue = conn.new_event_queue();
    let qh = queue.handle();
    conn.display().get_registry(&qh, ());

    let mut data = AppData {
        notifier: None,
        seat: None,
        on_idle,
    };
    queue.roundtrip(&mut data)?;
    let notifier = data
        .notifier
        .clone()
        .context("the compositor doesn't support ext_idle_notifier_v1")?;
    let seat = data.seat.clone().context("the compositor has no seat")?;

    // SAFETY: the fd is the connection's socket. `conn` is declared before
    // `fd`, so it is dropped after it and keeps the socket open.
    let fd = unsafe {
        AsyncFd::register_with_interest(
            ConnectionFd(conn.backend().poll_fd().as_raw_fd()),
            Interest::READABLE,
        )
    }
    .map_err(std::io::Error::from)
    .context("cannot watch the Wayland socket")?;

    let mut current: Option<ExtIdleNotificationV1> = None;
    timer.mark_changed();
    loop {
        tokio::select! {
            changed = timer.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
                if let Some(old) = current.take() {
                    old.destroy();
                }
                current = (*timer.borrow_and_update()).map(|t| {
                    let millis = u32::try_from(t.timeout.as_millis()).unwrap_or(u32::MAX);
                    notifier.get_idle_notification(millis, &seat, &qh, t.id)
                });
                conn.flush().context("Wayland flush failed")?;
            }
            dispatched = dispatch_events(&fd, &mut queue, &mut data) => dispatched?,
        }
    }
}

struct ConnectionFd(RawFd);

impl AsRawFd for ConnectionFd {
    fn as_raw_fd(&self) -> RawFd {
        self.0
    }
}

/// Waits for events from the compositor and dispatches them. Cancel-safe.
async fn dispatch_events(
    fd: &AsyncFd<ConnectionFd>,
    queue: &mut EventQueue<AppData>,
    data: &mut AppData,
) -> Result<()> {
    loop {
        queue.dispatch_pending(data)?;
        queue.flush()?;

        // `None` means events arrived meanwhile: dispatch those first.
        let Some(guard) = queue.prepare_read() else {
            continue;
        };
        let mut ready = fd.readable().await?;
        match guard.read() {
            Ok(_) => {
                ready.retain_ready();
                queue.dispatch_pending(data)?;
                return Ok(());
            }
            Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => ready.clear_ready(),
            Err(e) => return Err(e).context("Wayland read failed"),
        }
    }
}
