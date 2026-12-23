use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ClickActions, MediaClickAction};
use okshell_i18n::t;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
pub struct MediaInfoConfig {
    /// Show the artist on a second line below the title.
    pub show_artist: bool,
    /// The shortest the widget gets along the bar, in pixels. Shorter text is
    /// centered. Set it equal to `max_length` for a fixed size.
    pub min_length: u32,
    /// The longest the text can get along the bar, in pixels. Longer text
    /// scrolls back and forth. Never less than `min_length`.
    pub max_length: u32,
    /// How the text reads on left and right bars.
    pub vertical_text_direction: VerticalTextDirection,
    #[serde(flatten)]
    pub clicks: ClickActions<MediaClickAction>,
}

impl Default for MediaInfoConfig {
    fn default() -> Self {
        Self {
            show_artist: true,
            min_length: 150,
            max_length: 150,
            vertical_text_direction: VerticalTextDirection::TopToBottom,
            clicks: ClickActions::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerticalTextDirection {
    #[default]
    TopToBottom,
    BottomToTop,
}

impl VerticalTextDirection {
    pub const ALL: [VerticalTextDirection; 2] = [
        VerticalTextDirection::TopToBottom,
        VerticalTextDirection::BottomToTop,
    ];

    pub fn display_name(self) -> String {
        match self {
            VerticalTextDirection::TopToBottom => t!("vertical-text-direction-top-to-bottom"),
            VerticalTextDirection::BottomToTop => t!("vertical-text-direction-bottom-to-top"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_partial_config() {
        let config: MediaInfoConfig =
            serde_yaml::from_str("{ show_artist: false, vertical_text_direction: bottom_to_top }")
                .unwrap();
        assert_eq!(
            config,
            MediaInfoConfig {
                show_artist: false,
                vertical_text_direction: VerticalTextDirection::BottomToTop,
                ..MediaInfoConfig::default()
            }
        );
    }
}
