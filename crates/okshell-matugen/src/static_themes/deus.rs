use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BG: &str = "#2C323B";
    pub const BG_DARK: &str = "#242A32";
    pub const GREY: &str = "#666666";
    pub const GREY_DIM: &str = "#42464C";
    pub const FG_DIM: &str = "#BABABA";
    pub const FG: &str = "#EAEAEA";
    pub const WHITE: &str = "#FFFFFF";
    pub const RED: &str = "#D54E53";
    pub const BRIGHT_RED: &str = "#EC3E45";
    pub const ORANGE: &str = "#EDBF69";
    pub const YELLOW: &str = "#E5C07B";
    pub const GREEN: &str = "#98C379";
    pub const BRIGHT_GREEN: &str = "#90C966";
    pub const AQUA: &str = "#70C0BA";
    pub const BLUE: &str = "#83A598";
    pub const PURPLE: &str = "#C678DD";
    pub const BRIGHT_PURPLE: &str = "#C858E9";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG,
    on_surface_variant: FG_DIM,
    primary: AQUA,
    secondary: GREEN,
    tertiary: PURPLE,
    error: RED,
    outline: GREY,
    outline_variant: GREY_DIM,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: AQUA,
    blue: BLUE,
    purple: PURPLE,
    brown: BRIGHT_RED,
};

pub fn deus(okshell: OkShell) -> MatugenTheme {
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
