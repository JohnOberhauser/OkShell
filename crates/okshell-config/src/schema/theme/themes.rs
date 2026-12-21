use std::borrow::Cow;
use std::fmt;

use reactive_stores::Store;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

use crate::custom_themes::custom_themes;
use crate::schema::common::impl_patch_field;
use okshell_i18n::t;

#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, Store, JsonSchema,
)]
#[serde(expecting = "expected a built-in theme name or custom:<file name>")]
pub enum Themes {
    Default,
    Wallpaper,
    Bauhaus,
    BlackTurq,
    BloodRust,
    Boo,
    CatppuccinFrappe,
    CatppuccinLatte,
    CatppuccinMacchiato,
    CatppuccinMocha,
    CrimsonMoonlight,
    Cyberpunk,
    DesertPower,
    Deus,
    Dracula,
    Eldritch,
    Ethereal,
    EverforestDarkHard,
    EverforestDarkMedium,
    EverforestDarkSoft,
    EverforestLightHard,
    EverforestLightMedium,
    EverforestLightSoft,
    ForestStream,
    GruvboxDarkHard,
    GruvboxDarkMedium,
    GruvboxDarkSoft,
    GruvboxLightHard,
    GruvboxLightMedium,
    GruvboxLightSoft,
    Hackerman,
    InkyPinky,
    KanagawaDragon,
    KanagawaLotus,
    KanagawaWave,
    LuciusDark,
    LuciusLight,
    Miasma,
    MonokaiClassic,
    Nightfox,
    NordDark,
    NordLight,
    OceanicNext,
    OneDark,
    OsakaJade,
    Poimandres,
    Radioactive,
    Retro82,
    RosePine,
    RosePineDawn,
    RosePineMoon,
    Saga,
    Seoul,
    SolarizedDark,
    SolarizedLight,
    Solitude,
    SpaceDuck,
    SunsetCloud,
    Synthwave84,
    TokyoNight,
    TokyoNightStorm,
    TokyoNightLight,
    Varda,
    /// A theme file in `~/.config/okshell/themes/`, written `custom:<file name>`.
    #[serde(untagged)]
    Custom(CustomThemeId),
}

const CUSTOM_PREFIX: &str = "custom:";

/// The file name, without `.yaml`, of a custom theme.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct CustomThemeId(String);

impl CustomThemeId {
    pub(crate) fn new(file_stem: impl Into<String>) -> Self {
        Self(file_stem.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl JsonSchema for CustomThemeId {
    fn schema_name() -> Cow<'static, str> {
        "CustomThemeId".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({
            "type": "string",
            "title": "custom:<file name>",
            "pattern": "^custom:.+$"
        })
    }
}

impl fmt::Display for CustomThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{CUSTOM_PREFIX}{}", self.0)
    }
}

impl TryFrom<String> for CustomThemeId {
    type Error = String;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        match s.strip_prefix(CUSTOM_PREFIX).map(str::trim) {
            Some(id) if !id.is_empty() => Ok(Self::new(id)),
            _ => Err(format!("unknown theme {s:?}")),
        }
    }
}

impl From<CustomThemeId> for String {
    fn from(id: CustomThemeId) -> Self {
        id.to_string()
    }
}

impl_patch_field!(Themes);

impl Themes {
    /// The name shown in the UI. Theme names are proper names and stay in
    /// English, except for the two built-in schemes.
    pub fn label(&self) -> String {
        match self {
            Self::Default => t!("theme-name-default"),
            Self::Wallpaper => t!("theme-name-wallpaper"),
            Self::Custom(id) => custom_themes()
                .get_untracked()
                .get(id)
                .and_then(|theme| theme.name.clone())
                .unwrap_or_else(|| id.as_str().to_string()),
            other => other.proper_name().to_string(),
        }
    }

    /// English names. `label()` translates the built-in schemes.
    fn proper_name(&self) -> &str {
        match self {
            Self::Default => "Default",
            Self::Wallpaper => "Wallpaper",
            Self::Bauhaus => "Bauhaus",
            Self::BlackTurq => "Black Turq",
            Self::BloodRust => "Blood Rust",
            Self::Boo => "Boo",
            Self::CatppuccinFrappe => "Catppuccin Frappé",
            Self::CatppuccinLatte => "Catppuccin Latte",
            Self::CatppuccinMacchiato => "Catppuccin Macchiato",
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::CrimsonMoonlight => "Crimson Moonlight",
            Self::Cyberpunk => "Cyberpunk",
            Self::DesertPower => "Desert Power",
            Self::Deus => "Deus",
            Self::Dracula => "Dracula",
            Self::Eldritch => "Eldritch",
            Self::Ethereal => "Ethereal",
            Self::EverforestDarkHard => "Everforest Dark Hard",
            Self::EverforestDarkMedium => "Everforest Dark Medium",
            Self::EverforestDarkSoft => "Everforest Dark Soft",
            Self::EverforestLightHard => "Everforest Light Hard",
            Self::EverforestLightMedium => "Everforest Light Medium",
            Self::EverforestLightSoft => "Everforest Light Soft",
            Self::ForestStream => "Forest Stream",
            Self::GruvboxDarkHard => "Gruvbox Dark Hard",
            Self::GruvboxDarkMedium => "Gruvbox Dark Medium",
            Self::GruvboxDarkSoft => "Gruvbox Dark Soft",
            Self::GruvboxLightHard => "Gruvbox Light Hard",
            Self::GruvboxLightMedium => "Gruvbox Light Medium",
            Self::GruvboxLightSoft => "Gruvbox Light Soft",
            Self::Hackerman => "Hackerman",
            Self::InkyPinky => "InkyPinky",
            Self::KanagawaDragon => "Kanagawa Dragon",
            Self::KanagawaLotus => "Kanagawa Lotus",
            Self::KanagawaWave => "Kanagawa Wave",
            Self::LuciusDark => "Lucius Dark",
            Self::LuciusLight => "Lucius Light",
            Self::Miasma => "Miasma",
            Self::MonokaiClassic => "Monokai Classic",
            Self::Nightfox => "Nightfox",
            Self::NordDark => "Nord Dark",
            Self::NordLight => "Nord Light",
            Self::OneDark => "One Dark",
            Self::OceanicNext => "Oceanic Next",
            Self::OsakaJade => "Osaka Jade",
            Self::Poimandres => "Poimandres",
            Self::Radioactive => "Radioactive",
            Self::Retro82 => "Retro 82",
            Self::RosePine => "Rosé Pine",
            Self::RosePineDawn => "Rosé Pine Dawn",
            Self::RosePineMoon => "Rosé Pine Moon",
            Self::Saga => "Saga",
            Self::Seoul => "Seoul",
            Self::SolarizedDark => "Solarized Dark",
            Self::SolarizedLight => "Solarized Light",
            Self::Solitude => "Solitude",
            Self::SpaceDuck => "Space Duck",
            Self::SunsetCloud => "Sunset Cloud",
            Self::Synthwave84 => "Synthwave 84",
            Self::TokyoNight => "Tokyo Night",
            Self::TokyoNightStorm => "Tokyo Night Storm",
            Self::TokyoNightLight => "Tokyo Night Light",
            Self::Varda => "Varda",
            Self::Custom(id) => id.as_str(),
        }
    }

    /// Every theme that can be selected right now: the two built-in schemes, then
    /// the user's own themes by name, then the built-in themes.
    pub fn available() -> Vec<Self> {
        let mut custom: Vec<Self> = custom_themes()
            .get_untracked()
            .keys()
            .cloned()
            .map(Self::Custom)
            .collect();
        custom.sort_by_cached_key(|theme| theme.label().to_lowercase());

        let (schemes, themes) = Self::built_in().split_at(2);
        schemes
            .iter()
            .cloned()
            .chain(custom)
            .chain(themes.iter().cloned())
            .collect()
    }

    pub fn built_in() -> &'static [Self] {
        &[
            Self::Default,
            Self::Wallpaper,
            Self::Bauhaus,
            Self::BlackTurq,
            Self::BloodRust,
            Self::Boo,
            Self::CatppuccinFrappe,
            Self::CatppuccinLatte,
            Self::CatppuccinMacchiato,
            Self::CatppuccinMocha,
            Self::CrimsonMoonlight,
            Self::Cyberpunk,
            Self::DesertPower,
            Self::Deus,
            Self::Dracula,
            Self::Eldritch,
            Self::Ethereal,
            Self::EverforestDarkHard,
            Self::EverforestDarkMedium,
            Self::EverforestDarkSoft,
            Self::EverforestLightHard,
            Self::EverforestLightMedium,
            Self::EverforestLightSoft,
            Self::ForestStream,
            Self::GruvboxDarkHard,
            Self::GruvboxDarkMedium,
            Self::GruvboxDarkSoft,
            Self::GruvboxLightHard,
            Self::GruvboxLightMedium,
            Self::GruvboxLightSoft,
            Self::Hackerman,
            Self::InkyPinky,
            Self::KanagawaDragon,
            Self::KanagawaLotus,
            Self::KanagawaWave,
            Self::LuciusDark,
            Self::LuciusLight,
            Self::Miasma,
            Self::MonokaiClassic,
            Self::Nightfox,
            Self::NordDark,
            Self::NordLight,
            Self::OceanicNext,
            Self::OneDark,
            Self::OsakaJade,
            Self::Poimandres,
            Self::Radioactive,
            Self::Retro82,
            Self::RosePine,
            Self::RosePineDawn,
            Self::RosePineMoon,
            Self::Saga,
            Self::Seoul,
            Self::SolarizedDark,
            Self::SolarizedLight,
            Self::Solitude,
            Self::SpaceDuck,
            Self::SunsetCloud,
            Self::Synthwave84,
            Self::TokyoNight,
            Self::TokyoNightStorm,
            Self::TokyoNightLight,
            Self::Varda,
        ]
    }
}
