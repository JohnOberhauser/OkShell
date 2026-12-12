use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BACKGROUND: &str = "#282A36";
    pub const CURRENT_LINE: &str = "#44475A";
    pub const FOREGROUND: &str = "#F8F8F2";
    pub const COMMENT: &str = "#6272A4";
    pub const CYAN: &str = "#8BE9FD";
    pub const GREEN: &str = "#50FA7B";
    pub const ORANGE: &str = "#FFB86C";
    pub const PINK: &str = "#FF79C6";
    pub const PURPLE: &str = "#BD93F9";
    pub const RED: &str = "#FF5555";
    pub const YELLOW: &str = "#F1FA8C";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BACKGROUND,
    on_surface: FOREGROUND,
    on_surface_variant: FOREGROUND,
    primary: PURPLE,
    secondary: PINK,
    tertiary: CYAN,
    error: RED,
    outline: COMMENT,
    outline_variant: CURRENT_LINE,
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
    brown: RED,
};

pub fn dracula(okshell: OkShell) -> MatugenTheme {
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
