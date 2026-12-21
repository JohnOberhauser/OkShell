use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::widget_enum;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
#[serde(default)]
pub struct MediaControlsConfig {
    /// Shown in this order. Each button can appear at most once.
    pub buttons: Vec<MediaControlButton>,
}

impl Default for MediaControlsConfig {
    fn default() -> Self {
        Self {
            buttons: vec![
                MediaControlButton::Previous,
                MediaControlButton::PlayPause,
                MediaControlButton::Next,
            ],
        }
    }
}

widget_enum! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Store, JsonSchema)]
    pub enum MediaControlButton {
        Shuffle => "media-control-shuffle",
        Previous => "media-control-previous",
        PlayPause => "media-control-play-pause",
        Next => "media-control-next",
        Repeat => "media-control-repeat",
    }
}

impl MediaControlButton {
    /// A GIO action name for this button. Built from the variant name rather
    /// than the display name, which is translated and may not be ASCII.
    pub fn action_name(&self) -> String {
        self.variant_name().to_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_buttons_by_name() {
        let config: MediaControlsConfig =
            serde_yaml::from_str("buttons: [Shuffle, PlayPause, Repeat]").unwrap();
        assert_eq!(
            config.buttons,
            [
                MediaControlButton::Shuffle,
                MediaControlButton::PlayPause,
                MediaControlButton::Repeat
            ]
        );
    }

    #[test]
    fn missing_buttons_use_the_default() {
        let config: MediaControlsConfig = serde_yaml::from_str("{}").unwrap();
        assert_eq!(config, MediaControlsConfig::default());
    }
}
