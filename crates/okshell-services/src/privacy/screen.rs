use super::SensorUsage;
use crate::compositor::CompositorService;
use futures::StreamExt;

pub(super) async fn watch(compositor: &CompositorService, publish: impl Fn(SensorUsage)) {
    let mut screencasts = compositor.watch_screencasts();

    while let Some(names) = screencasts.next().await {
        publish(SensorUsage::new(!names.is_empty(), names));
    }
}
