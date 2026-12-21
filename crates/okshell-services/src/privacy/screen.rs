use super::SensorUsage;
use futures::StreamExt;
use wayle_hyprland::{HyprlandEvent, HyprlandService, ScreencastOwner};

/// Hyprland only reports captures starting and stopping, so one that was
/// already running when the shell started isn't known about.
pub(super) async fn watch(hyprland: &HyprlandService, publish: impl Fn(SensorUsage)) {
    let mut captures = Captures::default();
    let mut events = std::pin::pin!(hyprland.events());

    while let Some(event) = events.next().await {
        // The older `Screencast` event is sent as well, for the same capture.
        let HyprlandEvent::ScreencastV2 { state, owner, name } = event else {
            continue;
        };
        if state {
            captures.start(owner, name);
        } else {
            captures.stop(owner, &name);
        }
        publish(captures.usage());
    }
}

#[derive(Default)]
struct Captures(Vec<(ScreencastOwner, String)>);

impl Captures {
    fn start(&mut self, owner: ScreencastOwner, name: String) {
        self.0.push((owner, name));
    }

    fn stop(&mut self, owner: ScreencastOwner, name: &str) {
        // A window's title can change while it is captured. Fall back to any
        // capture of the same kind so the indicator doesn't get stuck on.
        let index = self
            .0
            .iter()
            .position(|(o, n)| *o == owner && n == name)
            .or_else(|| self.0.iter().position(|(o, _)| *o == owner));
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
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        assert_eq!(captures.usage().names, ["DP-1"]);

        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert!(captures.usage().active);
        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert_eq!(captures.usage(), SensorUsage::default());
    }

    #[test]
    fn a_renamed_window_still_stops() {
        let mut captures = Captures::default();
        captures.start(ScreencastOwner::Monitor, "DP-1".into());
        captures.start(ScreencastOwner::Window, "old title".into());
        captures.stop(ScreencastOwner::Window, "new title");
        assert_eq!(captures.usage().names, ["DP-1"]);
    }

    #[test]
    fn a_stop_without_a_start_is_ignored() {
        let mut captures = Captures::default();
        captures.stop(ScreencastOwner::Monitor, "DP-1");
        assert_eq!(captures.usage(), SensorUsage::default());
    }
}
