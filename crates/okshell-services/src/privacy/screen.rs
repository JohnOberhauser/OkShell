use super::SensorUsage;
use crate::compositor::{CompositorEvent, CompositorService, ScreencastSource};
use futures::StreamExt;

/// The compositor only reports captures starting and stopping, so one that was
/// already running when the shell started isn't known about.
pub(super) async fn watch(compositor: &CompositorService, publish: impl Fn(SensorUsage)) {
    let mut captures = Captures::default();
    let mut events = compositor.events();

    while let Some(event) = events.next().await {
        let CompositorEvent::Screencast {
            started,
            source,
            name,
        } = event
        else {
            continue;
        };
        if started {
            captures.start(source, name);
        } else {
            captures.stop(source, &name);
        }
        publish(captures.usage());
    }
}

#[derive(Default)]
struct Captures(Vec<(ScreencastSource, String)>);

impl Captures {
    fn start(&mut self, source: ScreencastSource, name: String) {
        self.0.push((source, name));
    }

    fn stop(&mut self, source: ScreencastSource, name: &str) {
        // A window's title can change while it is captured. Fall back to any
        // capture of the same kind so the indicator doesn't get stuck on.
        let index = self
            .0
            .iter()
            .position(|(s, n)| *s == source && n == name)
            .or_else(|| self.0.iter().position(|(s, _)| *s == source));
        if let Some(index) = index {
            self.0.remove(index);
        }
    }

    fn usage(&self) -> SensorUsage {
        SensorUsage::new(
            !self.0.is_empty(),
            self.0.iter().map(|(_, name)| name.clone()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_active_until_every_capture_stops() {
        let mut captures = Captures::default();
        captures.start(ScreencastSource::Output, "DP-1".into());
        captures.start(ScreencastSource::Output, "DP-1".into());
        assert_eq!(captures.usage().names, ["DP-1"]);

        captures.stop(ScreencastSource::Output, "DP-1");
        assert!(captures.usage().active);
        captures.stop(ScreencastSource::Output, "DP-1");
        assert_eq!(captures.usage(), SensorUsage::default());
    }

    #[test]
    fn a_renamed_window_still_stops() {
        let mut captures = Captures::default();
        captures.start(ScreencastSource::Output, "DP-1".into());
        captures.start(ScreencastSource::Window, "old title".into());
        captures.stop(ScreencastSource::Window, "new title");
        assert_eq!(captures.usage().names, ["DP-1"]);
    }

    #[test]
    fn a_stop_without_a_start_is_ignored() {
        let mut captures = Captures::default();
        captures.stop(ScreencastSource::Output, "DP-1");
        assert_eq!(captures.usage(), SensorUsage::default());
    }
}
