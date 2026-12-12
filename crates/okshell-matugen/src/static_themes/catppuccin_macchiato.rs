use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const ROSEWATER: &str = "#F4DBD6";
    pub const FLAMINGO: &str = "#F0C6C6";
    pub const PINK: &str = "#F5BDE6";
    pub const MAUVE: &str = "#C6A0F6";
    pub const RED: &str = "#ED8796";
    pub const MAROON: &str = "#EE99A0";
    pub const PEACH: &str = "#F5A97F";
    pub const YELLOW: &str = "#EED49F";
    pub const GREEN: &str = "#A6DA95";
    pub const TEAL: &str = "#8BD5CA";
    pub const SKY: &str = "#91D7E3";
    pub const SAPPHIRE: &str = "#7DC4E4";
    pub const BLUE: &str = "#8AADF4";
    pub const LAVENDER: &str = "#B7BDF8";
    pub const TEXT: &str = "#CAD3F5";
    pub const SUBTEXT1: &str = "#B8C0E0";
    pub const SUBTEXT0: &str = "#A5ADCB";
    pub const OVERLAY2: &str = "#939AB7";
    pub const OVERLAY1: &str = "#8087A2";
    pub const OVERLAY0: &str = "#6E738D";
    pub const SURFACE2: &str = "#5B6078";
    pub const SURFACE1: &str = "#494D64";
    pub const SURFACE0: &str = "#363A4F";
    pub const BASE: &str = "#24273A";
    pub const MANTLE: &str = "#1E2030";
    pub const CRUST: &str = "#181926";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BASE,
    on_surface: TEXT,
    on_surface_variant: SUBTEXT1,
    primary: LAVENDER,
    secondary: FLAMINGO,
    tertiary: TEAL,
    error: RED,
    outline: SUBTEXT0,
    outline_variant: OVERLAY0,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: PEACH,
    yellow: YELLOW,
    green: GREEN,
    cyan: TEAL,
    blue: BLUE,
    purple: MAUVE,
    brown: FLAMINGO,
};

pub fn catppuccin_macchiato(okshell: OkShell) -> MatugenTheme {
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
