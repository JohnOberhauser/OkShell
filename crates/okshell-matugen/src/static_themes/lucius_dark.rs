use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    GREY7 = "#121212",
    GREY15 = "#262626",
    GREY19 = "#303030",
    GREY23 = "#3A3A3A",
    GREY27 = "#444444",
    GREY30 = "#4E4E4E",
    GREY35 = "#585858",
    GREY50 = "#808080",
    GREY70 = "#B2B2B2",
    GREY84 = "#D7D7D7",
    GREY89 = "#E4E4E4",
    GREY93 = "#EEEEEE",
    RED = "#FF8787",
    BRIGHT_RED = "#FF5F5F",
    DEEP_RED = "#870000",
    ORANGE = "#D7875F",
    YELLOW = "#D7D7AF",
    GREEN = "#AFD787",
    SAGE = "#AFD7AF",
    TEAL = "#87D7AF",
    CYAN = "#87D7D7",
    BLUE = "#87D7FF",
    SKY = "#5FAFD7",
    DEEP_BLUE = "#005F87",
    PURPLE = "#D7AFD7",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: GREY19,
    on_surface: GREY84,
    on_surface_variant: GREY70,
    primary: BLUE,
    secondary: GREEN,
    tertiary: PURPLE,
    error: BRIGHT_RED,
    outline: GREY50,
    outline_variant: GREY30,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: BLUE,
    purple: PURPLE,
    brown: TEAL,
};

pub fn lucius_dark(okshell: OkShell) -> MatugenTheme {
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
