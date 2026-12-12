use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const ABYSS: &str = "#060B1E";
    pub const MIDNIGHT: &str = "#0E1530";
    pub const DUSK: &str = "#3C486D";
    pub const TWILIGHT: &str = "#6D7DB6";
    pub const HAZE: &str = "#A3BFD1";
    pub const MIST: &str = "#DFEAF0";
    pub const PEACH: &str = "#FFCEAD";
    pub const LAVENDER: &str = "#C2C4F0";
    pub const PERIWINKLE: &str = "#7D82D9";
    pub const ORCHID: &str = "#C89DC1";
    pub const PETAL: &str = "#EAD7E7";
    pub const BLUSH: &str = "#FAAAA9";
    pub const EMBER: &str = "#ED5B5A";
    pub const TANGERINE: &str = "#F99957";
    pub const GOLD: &str = "#E9BB4F";
    pub const SAGE: &str = "#92A593";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: ABYSS,
    on_surface: PEACH,
    on_surface_variant: HAZE,
    primary: PERIWINKLE,
    secondary: PEACH,
    tertiary: ORCHID,
    error: EMBER,
    outline: TWILIGHT,
    outline_variant: DUSK,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: EMBER,
    orange: TANGERINE,
    yellow: GOLD,
    green: SAGE,
    cyan: HAZE,
    blue: PERIWINKLE,
    purple: ORCHID,
    brown: BLUSH,
};

pub fn ethereal(okshell: OkShell) -> MatugenTheme {
    MatugenTheme {
        okshell,
        image: String::new(),
        is_dark_mode: ROLES.is_dark_mode,
        mode: if ROLES.is_dark_mode { "dark" } else { "light" }.to_string(),
        base16: build_base16(&ROLES, &HUES),
        palettes: Palettes::default(),
        colors: build_colors(&ROLES),
    }
}
