use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BLACK: &str = "#000000";
    pub const DARK_BLUE: &str = "#00008B";
    pub const INDIGO: &str = "#4B0082";
    pub const TEAL: &str = "#008080";
    pub const SKY_BLUE: &str = "#87CEEB";
    pub const YELLOW: &str = "#FFFF00";
    pub const RED: &str = "#FF0000";
    pub const ORANGE: &str = "#FFA500";
    pub const LIGHT_PINK: &str = "#FFB6C1";
    pub const LIME: &str = "#00FF00";
    pub const CYAN: &str = "#00FFFF";
    pub const MAGENTA: &str = "#FF00FF";
    pub const ORANGE_RED: &str = "#FF4500";
    pub const DEEP_PINK: &str = "#FF1493";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BLACK,
    on_surface: YELLOW,
    on_surface_variant: YELLOW,
    primary: CYAN,
    secondary: MAGENTA,
    tertiary: LIME,
    error: RED,
    outline: INDIGO,
    outline_variant: DARK_BLUE,
    container_tint: Some(DARK_BLUE),
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: LIGHT_PINK,
    green: LIME,
    cyan: CYAN,
    blue: CYAN,
    purple: MAGENTA,
    brown: ORANGE_RED,
};

pub fn cyberpunk(okshell: OkShell) -> MatugenTheme {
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
