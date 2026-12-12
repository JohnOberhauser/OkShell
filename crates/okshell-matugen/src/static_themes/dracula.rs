use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BACKGROUND = "#282A36",
    CURRENT_LINE = "#44475A",
    FOREGROUND = "#F8F8F2",
    COMMENT = "#6272A4",
    CYAN = "#8BE9FD",
    GREEN = "#50FA7B",
    ORANGE = "#FFB86C",
    PINK = "#FF79C6",
    PURPLE = "#BD93F9",
    RED = "#FF5555",
    YELLOW = "#F1FA8C",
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
