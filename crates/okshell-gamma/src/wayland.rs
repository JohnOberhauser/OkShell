//! The Wayland side of the gamma service: one `zwlr_gamma_control_v1` per
//! output, kept up to date as outputs come and go.
//!
//! Outputs are tracked by their registry global, so a monitor that is
//! unplugged or disconnects during suspend and then comes back (as a new
//! global) gets a fresh gamma control. A control the compositor gives up
//! (`failed`) is destroyed and retried by [`GammaManager::retry_failed`].
//! Either way, once an output reports its ramp size, [`GammaManager::take_needs_apply`]
//! tells the caller to apply the current temperature again.

use std::io::ErrorKind;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd, RawFd};

use anyhow::{Context, Result, bail};
use tokio::io::Interest;
use tokio::io::unix::AsyncFd;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle,
    backend::WaylandError,
    delegate_noop,
    protocol::{wl_output, wl_registry},
};
use wayland_protocols_wlr::gamma_control::v1::client::{
    zwlr_gamma_control_manager_v1::ZwlrGammaControlManagerV1,
    zwlr_gamma_control_v1::{self, ZwlrGammaControlV1},
};

use crate::ramp::build_ramp;

struct Output {
    /// The output's registry global name, which identifies it.
    global: u32,
    wl: wl_output::WlOutput,
    ctrl: Option<ZwlrGammaControlV1>,
    /// 0 until the control reports `gamma_size`.
    ramp_size: usize,
    /// The compositor gave up the control; it should be created again.
    failed: bool,
    /// The failure was already logged, so retries don't spam the log.
    failure_logged: bool,
}

struct AppData {
    manager: Option<ZwlrGammaControlManagerV1>,
    outputs: Vec<Output>,
    /// An output got a (new) gamma control since the last apply.
    needs_apply: bool,
}

impl AppData {
    fn output_mut(&mut self, global: u32) -> Option<&mut Output> {
        self.outputs.iter_mut().find(|o| o.global == global)
    }
}

fn create_control(
    manager: &ZwlrGammaControlManagerV1,
    output: &mut Output,
    qh: &QueueHandle<AppData>,
) {
    output.ctrl = Some(manager.get_gamma_control(&output.wl, qh, output.global));
    output.ramp_size = 0;
    output.failed = false;
}

// ── Dispatch: registry ────────────────────────────────────────────────────────

impl Dispatch<wl_registry::WlRegistry, ()> for AppData {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        match event {
            wl_registry::Event::Global {
                name,
                interface,
                version,
            } => match interface.as_str() {
                "zwlr_gamma_control_manager_v1" => {
                    let manager = registry.bind::<ZwlrGammaControlManagerV1, _, _>(
                        name,
                        version.min(1),
                        qh,
                        (),
                    );
                    // Outputs announced before the manager have no control yet.
                    for output in state.outputs.iter_mut().filter(|o| o.ctrl.is_none()) {
                        create_control(&manager, output, qh);
                    }
                    state.manager = Some(manager);
                }
                "wl_output" => {
                    let wl =
                        registry.bind::<wl_output::WlOutput, _, _>(name, version.min(4), qh, ());
                    let mut output = Output {
                        global: name,
                        wl,
                        ctrl: None,
                        ramp_size: 0,
                        failed: false,
                        failure_logged: false,
                    };
                    if let Some(manager) = &state.manager {
                        create_control(manager, &mut output, qh);
                    }
                    state.outputs.push(output);
                }
                _ => {}
            },
            wl_registry::Event::GlobalRemove { name } => {
                let Some(idx) = state.outputs.iter().position(|o| o.global == name) else {
                    return;
                };
                let output = state.outputs.remove(idx);
                if let Some(ctrl) = output.ctrl {
                    ctrl.destroy();
                }
                if output.wl.version() >= 3 {
                    output.wl.release();
                }
            }
            _ => {}
        }
    }
}

// ── Dispatch: gamma control manager (no events) ───────────────────────────────

impl Dispatch<ZwlrGammaControlManagerV1, ()> for AppData {
    fn event(
        _: &mut Self,
        _: &ZwlrGammaControlManagerV1,
        _: <ZwlrGammaControlManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

// ── Dispatch: per-output gamma control ───────────────────────────────────────

impl Dispatch<ZwlrGammaControlV1, u32> for AppData {
    fn event(
        state: &mut Self,
        _: &ZwlrGammaControlV1,
        event: zwlr_gamma_control_v1::Event,
        global: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_gamma_control_v1::Event::GammaSize { size } => {
                if let Some(output) = state.output_mut(*global) {
                    output.ramp_size = size as usize;
                    output.failure_logged = false;
                    state.needs_apply = true;
                }
            }
            zwlr_gamma_control_v1::Event::Failed => {
                let Some(output) = state.output_mut(*global) else {
                    return;
                };
                // The protocol says a failed control is useless; destroy it
                // and try again later with a new one.
                if let Some(ctrl) = output.ctrl.take() {
                    ctrl.destroy();
                }
                output.ramp_size = 0;
                output.failed = true;
                if !output.failure_logged {
                    output.failure_logged = true;
                    eprintln!(
                        "okshell-gamma: compositor gave up gamma control for output {global}, \
                         will keep retrying"
                    );
                }
            }
            _ => {}
        }
    }
}

// wl_output: we don't need any events (name is nice-to-have but not required).
delegate_noop!(AppData: ignore wl_output::WlOutput);

// ── GammaManager ─────────────────────────────────────────────────────────────

/// The Wayland connection's fd, for waiting on it with tokio.
struct ConnectionFd(RawFd);

impl AsRawFd for ConnectionFd {
    fn as_raw_fd(&self) -> RawFd {
        self.0
    }
}

pub struct GammaManager {
    // `fd` borrows the connection's socket, so it is declared (and dropped)
    // before the connection.
    fd: AsyncFd<ConnectionFd>,
    conn: Connection,
    queue: EventQueue<AppData>,
    qh: QueueHandle<AppData>,
    data: AppData,
}

impl GammaManager {
    /// Connect to the Wayland display and prepare gamma controls for all outputs.
    ///
    /// Must be called inside a tokio runtime with IO enabled.
    ///
    /// Returns an error if the compositor does not advertise
    /// `zwlr_gamma_control_manager_v1`
    pub fn connect() -> Result<Self> {
        let conn = Connection::connect_to_env().context("failed to connect to Wayland display")?;
        let mut queue = conn.new_event_queue();
        let qh = queue.handle();

        conn.display().get_registry(&qh, ());

        let mut data = AppData {
            manager: None,
            outputs: Vec::new(),
            needs_apply: false,
        };

        // Roundtrip 1: discover globals; controls are created as the manager
        // and outputs are announced.
        queue
            .roundtrip(&mut data)
            .context("Wayland roundtrip 1 failed")?;

        if data.manager.is_none() {
            bail!(
                "compositor does not support zwlr_gamma_control_manager_v1\n\
                 (this protocol is available on wlroots compositors like Hyprland and Sway,\n\
                  but not on GNOME or KDE which manage gamma internally)"
            );
        }

        // Roundtrip 2: collect gamma_size events.
        queue
            .roundtrip(&mut data)
            .context("Wayland roundtrip 2 failed")?;

        let raw_fd = conn.backend().poll_fd().as_raw_fd();
        // SAFETY: the fd is the connection's socket, which stays open as long
        // as `conn`, and `fd` is dropped before `conn` (field order).
        let fd =
            unsafe { AsyncFd::register_with_interest(ConnectionFd(raw_fd), Interest::READABLE) }
                .map_err(std::io::Error::from)
                .context("failed to watch Wayland socket")?;

        Ok(Self {
            fd,
            conn,
            queue,
            qh,
            data,
        })
    }

    /// Wait for events from the compositor and dispatch them.
    ///
    /// Cancel-safe: events read but not yet dispatched stay queued and are
    /// dispatched by the next call (or the next roundtrip).
    pub async fn dispatch_events(&mut self) -> Result<()> {
        loop {
            self.queue
                .dispatch_pending(&mut self.data)
                .context("Wayland dispatch failed")?;
            self.queue.flush().context("Wayland flush failed")?;

            // `None` means events arrived meanwhile: dispatch those first.
            let Some(guard) = self.queue.prepare_read() else {
                continue;
            };
            let mut ready = self.fd.readable().await?;
            match guard.read() {
                Ok(_) => {
                    ready.retain_ready();
                    self.queue
                        .dispatch_pending(&mut self.data)
                        .context("Wayland dispatch failed")?;
                    return Ok(());
                }
                Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => {
                    ready.clear_ready();
                }
                Err(e) => return Err(e).context("Wayland read failed"),
            }
        }
    }

    /// Whether an output's gamma control failed and is waiting to be retried.
    pub fn has_failed_outputs(&self) -> bool {
        self.data.outputs.iter().any(|o| o.failed)
    }

    /// Ask for a new gamma control on every output whose control failed.
    pub fn retry_failed(&mut self) -> Result<()> {
        let Some(manager) = &self.data.manager else {
            return Ok(());
        };
        for output in self.data.outputs.iter_mut().filter(|o| o.failed) {
            create_control(manager, output, &self.qh);
        }
        self.conn.flush().context("Wayland flush failed")?;
        Ok(())
    }

    /// Whether an output got a new gamma control since the last call, and so
    /// needs the current temperature applied.
    pub fn take_needs_apply(&mut self) -> bool {
        std::mem::take(&mut self.data.needs_apply)
    }

    /// Apply a raw temperature in Kelvin directly to all outputs.
    pub fn apply_temp(&mut self, temp_k: u32) -> Result<()> {
        // Keep all fds alive in this Vec until after the roundtrip.
        // set_gamma() only queues the request; the compositor reads the fd
        // during the flush/roundtrip, so closing early causes a size mismatch.
        let mut _fds: Vec<OwnedFd> = Vec::new();

        for output in &self.data.outputs {
            if output.ramp_size == 0 {
                // gamma_size not received yet; it will be applied once it is.
                continue;
            }
            let Some(ref ctrl) = output.ctrl else {
                continue;
            };

            let ramp = build_ramp(temp_k, 1.0, output.ramp_size);
            let fd = ramp_to_memfd(&ramp).context("failed to create memfd for gamma ramp")?;
            ctrl.set_gamma(fd.as_fd());
            _fds.push(fd);
        }

        self.queue
            .roundtrip(&mut self.data)
            .context("Wayland flush after set_gamma failed")?;

        // _fds drops here, after the roundtrip has completed.
        Ok(())
    }
}

// ── fd helper ────────────────────────────────────────────────────────────────

/// Write `ramp` into an anonymous temp file and return its fd.
///
/// mkstemp → ftruncate to exact byte size → mmap → write → munmap.
///
/// The compositor validates the fd via fstat against
/// `ramp_size * 3 * sizeof(u16)`. ftruncate is what sets that size;
/// a plain write_all does not, which is why the previous memfd approach
/// produced a size mismatch error.
fn ramp_to_memfd(ramp: &[u16]) -> Result<OwnedFd> {
    let byte_len = std::mem::size_of_val(ramp);

    // mkstemp + immediate unlink: anonymous temp file, cleaned up on close.
    let raw_fd = unsafe {
        let mut template: Vec<u8> = b"/tmp/okshell-gamma-XXXXXX".to_vec();
        template.push(0u8);
        let fd = libc::mkstemp(template.as_mut_ptr() as *mut libc::c_char);
        if fd < 0 {
            return Err(std::io::Error::last_os_error()).context("mkstemp");
        }
        libc::unlink(template.as_ptr() as *const libc::c_char);
        fd
    };

    // ftruncate to the exact expected size — this is what the compositor checks.
    if unsafe { libc::ftruncate(raw_fd, byte_len as libc::off_t) } < 0 {
        unsafe { libc::close(raw_fd) };
        return Err(std::io::Error::last_os_error()).context("ftruncate");
    }

    // mmap and copy the ramp data in.
    let ptr = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            byte_len,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            raw_fd,
            0,
        )
    };
    if ptr == libc::MAP_FAILED {
        unsafe { libc::close(raw_fd) };
        return Err(std::io::Error::last_os_error()).context("mmap");
    }

    unsafe {
        std::ptr::copy_nonoverlapping(ramp.as_ptr() as *const u8, ptr as *mut u8, byte_len);
        libc::munmap(ptr, byte_len);
    }

    Ok(unsafe { OwnedFd::from_raw_fd(raw_fd) })
}
