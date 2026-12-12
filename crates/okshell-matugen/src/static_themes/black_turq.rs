use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const VOID: &str = "#0A0A0A";
    pub const ONYX: &str = "#141416";
    pub const GRAPHITE: &str = "#322F3B";
    pub const SLATE: &str = "#485362";
    pub const PEWTER: &str = "#5A676B";
    pub const FROST: &str = "#C8DCDC";
    pub const MIST: &str = "#D2D9DB";
    pub const ICE: &str = "#C4D8E2";
    pub const CRIMSON: &str = "#D35F5F";
    pub const POWDER: &str = "#A9D1D7";
    pub const MINT: &str = "#8FECD5";
    pub const CELESTE: &str = "#ADF0E9";
    pub const TURQUOISE: &str = "#75DDDD";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: VOID,
    on_surface: FROST,
    on_surface_variant: POWDER,
    primary: CELESTE,
    secondary: MINT,
    tertiary: POWDER,
    error: CRIMSON,
    outline: SLATE,
    outline_variant: GRAPHITE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CRIMSON,
    orange: POWDER,
    yellow: ICE,
    green: MINT,
    cyan: CELESTE,
    blue: TURQUOISE,
    purple: POWDER,
    brown: CRIMSON,
};

pub fn black_turq(okshell: OkShell) -> MatugenTheme {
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
