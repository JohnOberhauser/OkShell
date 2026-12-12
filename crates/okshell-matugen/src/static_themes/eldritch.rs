use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BACKGROUND: &str = "#212337";
    pub const CURRENT_LINE: &str = "#323449";
    pub const BORDER: &str = "#3D4060";
    pub const FOREGROUND: &str = "#EBFAFA";
    pub const COMMENT: &str = "#7081D0";
    pub const CYAN: &str = "#04D1F9";
    pub const GREEN: &str = "#37F499";
    pub const ORANGE: &str = "#F7C67F";
    pub const PINK: &str = "#F265B5";
    pub const PURPLE: &str = "#A48CF2";
    pub const RED: &str = "#F16C75";
    pub const YELLOW: &str = "#F1FC79";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BACKGROUND,
    on_surface: FOREGROUND,
    on_surface_variant: COMMENT,
    primary: GREEN,
    secondary: CYAN,
    tertiary: PURPLE,
    error: RED,
    outline: COMMENT,
    outline_variant: BORDER,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: PURPLE,
    purple: PINK,
    brown: ORANGE,
};

pub fn eldritch(okshell: OkShell) -> MatugenTheme {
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
