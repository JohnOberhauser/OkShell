mod attributes;
mod custom_theme;
mod icons;
mod matugen;
mod overrides;
mod themes;

pub use attributes::*;
pub use custom_theme::*;
pub use icons::*;
pub use matugen::*;
pub use overrides::*;
pub use themes::*;

use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct Theme {
    pub icons: Icons,
    pub theme: Themes,
    pub overrides: ThemeOverrides,
    pub matugen: Matugen,
    pub css_file: String,
    pub attributes: ThemeAttributes,
    /// Tint the user's picture to match a static color scheme.
    pub avatar_theme_filter: bool,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            icons: Icons::default(),
            theme: Themes::Default,
            overrides: ThemeOverrides::default(),
            matugen: Matugen::default(),
            css_file: String::new(),
            attributes: ThemeAttributes::default(),
            avatar_theme_filter: false,
        }
    }
}
