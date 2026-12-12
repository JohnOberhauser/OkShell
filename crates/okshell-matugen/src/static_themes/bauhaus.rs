use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const INK: &str = "#101318";
    pub const CHARCOAL: &str = "#161B22";
    pub const SLATE: &str = "#2B3040";
    pub const STEEL: &str = "#98A0AE";
    pub const SILVER: &str = "#C6CED8";
    pub const PAPER: &str = "#EAEFF5";
    pub const VERMILION: &str = "#E37B66";
    pub const TERRACOTTA: &str = "#CB886D";
    pub const OCHRE: &str = "#E0A568";
    pub const AMBER: &str = "#E7A46F";
    pub const TEAL: &str = "#789FA2";
    pub const SAGE: &str = "#809D9E";
    pub const DUSK: &str = "#8999AA";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: INK,
    on_surface: PAPER,
    on_surface_variant: SILVER,
    primary: VERMILION,
    secondary: OCHRE,
    tertiary: SAGE,
    error: TERRACOTTA,
    outline: STEEL,
    outline_variant: SLATE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: TERRACOTTA,
    orange: OCHRE,
    yellow: AMBER,
    green: TEAL,
    cyan: SAGE,
    blue: VERMILION,
    purple: DUSK,
    brown: OCHRE,
};

pub fn bauhaus(okshell: OkShell) -> MatugenTheme {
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
