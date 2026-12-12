use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const ROSEWATER: &str = "#F5E0DC";
    pub const FLAMINGO: &str = "#F2CDCD";
    pub const PINK: &str = "#F5C2E7";
    pub const MAUVE: &str = "#CBA6F7";
    pub const RED: &str = "#F38BA8";
    pub const MAROON: &str = "#EBA0AC";
    pub const PEACH: &str = "#FAB387";
    pub const YELLOW: &str = "#F9E2AF";
    pub const GREEN: &str = "#A6E3A1";
    pub const TEAL: &str = "#94E2D5";
    pub const SKY: &str = "#89DCEB";
    pub const SAPPHIRE: &str = "#74C7EC";
    pub const BLUE: &str = "#89B4FA";
    pub const LAVENDER: &str = "#B4BEFE";
    pub const TEXT: &str = "#CDD6F4";
    pub const SUBTEXT1: &str = "#BAC2DE";
    pub const SUBTEXT0: &str = "#A6ADC8";
    pub const OVERLAY2: &str = "#9399B2";
    pub const OVERLAY1: &str = "#7F849C";
    pub const OVERLAY0: &str = "#6C7086";
    pub const SURFACE2: &str = "#585B70";
    pub const SURFACE1: &str = "#45475A";
    pub const SURFACE0: &str = "#313244";
    pub const BASE: &str = "#1E1E2E";
    pub const MANTLE: &str = "#181825";
    pub const CRUST: &str = "#11111B";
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

pub fn catppuccin_mocha(okshell: OkShell) -> MatugenTheme {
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
