use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const ROSEWATER: &str = "#DC8A78";
    pub const FLAMINGO: &str = "#DD7878";
    pub const PINK: &str = "#EA76CB";
    pub const MAUVE: &str = "#8839EF";
    pub const RED: &str = "#D20F39";
    pub const MAROON: &str = "#E64553";
    pub const PEACH: &str = "#FE640B";
    pub const YELLOW: &str = "#DF8E1D";
    pub const GREEN: &str = "#40A02B";
    pub const TEAL: &str = "#179299";
    pub const SKY: &str = "#04A5E5";
    pub const SAPPHIRE: &str = "#209FB5";
    pub const BLUE: &str = "#1E66F5";
    pub const LAVENDER: &str = "#7287FD";
    pub const TEXT: &str = "#4C4F69";
    pub const SUBTEXT1: &str = "#5C5F77";
    pub const SUBTEXT0: &str = "#6C6F85";
    pub const OVERLAY2: &str = "#7C7F93";
    pub const OVERLAY1: &str = "#8C8FA1";
    pub const OVERLAY0: &str = "#9CA0B0";
    pub const SURFACE2: &str = "#ACB0BE";
    pub const SURFACE1: &str = "#BCC0CC";
    pub const SURFACE0: &str = "#CCD0DA";
    pub const BASE: &str = "#EFF1F5";
    pub const MANTLE: &str = "#E6E9EF";
    pub const CRUST: &str = "#DCE0E8";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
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

pub fn catppuccin_latte(okshell: OkShell) -> MatugenTheme {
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
