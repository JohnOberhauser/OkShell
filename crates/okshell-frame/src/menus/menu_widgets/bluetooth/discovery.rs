//! Shared Bluetooth discovery for every Bluetooth menu widget.
//!
//! More than one widget can want discovery at once (e.g. an open menu gets
//! rebuilt: the old widget is torn down while the new one starts). Each
//! widget acquires and releases; discovery runs while anyone holds it. One
//! worker handles the requests in the order they were sent, so a late "stop"
//! from a dropped widget can't land after a newer "start".

use okshell_services::bluetooth_service;
use std::sync::OnceLock;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

enum Request {
    Acquire,
    Release,
    Restart,
}

static WORKER: OnceLock<UnboundedSender<Request>> = OnceLock::new();

fn send(request: Request) {
    let tx = WORKER.get_or_init(|| {
        let (tx, mut rx) = unbounded_channel();
        tokio::spawn(async move {
            let mut users: usize = 0;
            while let Some(request) = rx.recv().await {
                match request {
                    Request::Acquire => {
                        users += 1;
                        if users == 1 {
                            let _ = bluetooth_service().start_discovery().await;
                        }
                    }
                    Request::Restart => {
                        // Discovery dies with the adapter's power, and a start
                        // sent while it was off failed. Try again if wanted.
                        if users > 0 {
                            let _ = bluetooth_service().start_discovery().await;
                        }
                    }
                    Request::Release => {
                        if users == 0 {
                            continue;
                        }
                        users -= 1;
                        if users == 0 {
                            let _ = bluetooth_service().stop_discovery().await;
                        }
                    }
                }
            }
        });
        tx
    });
    let _ = tx.send(request);
}

/// Start discovery, unless another widget already has it running.
pub(crate) fn acquire_discovery() {
    send(Request::Acquire);
}

/// Start discovery again if any widget wants it, e.g. after powering on.
pub(crate) fn restart_discovery() {
    send(Request::Restart);
}

/// Stop discovery once no widget still wants it. Call once per acquire.
pub(crate) fn release_discovery() {
    send(Request::Release);
}
