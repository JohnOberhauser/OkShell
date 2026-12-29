use super::SensorUsage;
use super::viewers::Viewers;
use crate::compositor::CompositorService;
use futures::StreamExt;
use tracing::warn;

pub(super) async fn watch(compositor: &CompositorService, publish: impl Fn(SensorUsage)) {
    let mut screencasts = compositor.watch_screencasts();
    let mut captured = Vec::new();
    // Only runs during a capture, since the PipeWire graph changes a lot.
    let mut viewers = None;

    loop {
        tokio::select! {
            names = screencasts.next() => {
                let Some(names) = names else { return };
                if names.is_empty() {
                    viewers = None;
                } else if viewers.is_none() {
                    viewers = Viewers::start()
                        .inspect_err(|err| {
                            warn!(error = %err, "Can't run pw-dump to see who the screen is shared with");
                        })
                        .ok();
                }
                captured = names;
            }
            () = viewers_changed(&mut viewers) => {}
        }

        let names = viewers.as_ref().map(Viewers::names).unwrap_or_default();
        publish(SensorUsage::new(!captured.is_empty(), names).capturing(captured.clone()));
    }
}

async fn viewers_changed(viewers: &mut Option<Viewers>) {
    match viewers {
        Some(running) => {
            if !running.changed().await {
                *viewers = None;
            }
        }
        None => std::future::pending().await,
    }
}
