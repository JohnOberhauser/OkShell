use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const NIGHT: &str = "#11100F";
    pub const CAVE: &str = "#161413";
    pub const BASALT: &str = "#1A1817";
    pub const FLINT: &str = "#1E1C1B";
    pub const STONE: &str = "#22201E";
    pub const ROCK: &str = "#33302D";
    pub const ASH: &str = "#55504D";
    pub const DUST: &str = "#A1A09F";
    pub const SPICE: &str = "#B5745A";
    pub const SAND: &str = "#AF8F6B";
    pub const SAGE: &str = "#9EA886";
    pub const OASIS: &str = "#385752";
    pub const MIRAGE: &str = "#8EBABB";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT,
    on_surface: DUST,
    on_surface_variant: DUST,
    primary: ASH,
    secondary: MIRAGE,
    tertiary: SAND,
    error: SPICE,
    outline: ROCK,
    outline_variant: STONE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: SPICE,
    orange: SAND,
    yellow: SAGE,
    green: OASIS,
    cyan: MIRAGE,
    blue: ASH,
    purple: ASH,
    brown: SPICE,
};

pub fn desert_power(okshell: OkShell) -> MatugenTheme {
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
