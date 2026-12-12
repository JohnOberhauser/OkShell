use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    WHITE = "#FFFFFF",
    GREY93 = "#EEEEEE",
    GREY89 = "#E4E4E4",
    GREY85 = "#DADADA",
    GREY82 = "#D0D0D0",
    GREY78 = "#C6C6C6",
    GREY62 = "#9E9E9E",
    GREY50 = "#808080",
    GREY39 = "#626262",
    GREY27 = "#444444",
    GREY19 = "#303030",
    GREY11 = "#1C1C1C",
    BLACK = "#000000",
    RED = "#AF0000",
    DEEP_RED = "#870000",
    ROSE = "#D7AFAF",
    ORANGE = "#AF5F00",
    YELLOW = "#875F00",
    GREEN = "#008700",
    DEEP_GREEN = "#005F00",
    TEAL = "#00875F",
    CYAN = "#008787",
    BLUE = "#005FAF",
    DEEP_BLUE = "#005F87",
    PALE_BLUE = "#AFD7FF",
    SKY_BLUE = "#87D7FF",
    PURPLE = "#870087",
    DEEP_PURPLE = "#5F005F",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: GREY93,
    on_surface: GREY27,
    on_surface_variant: GREY39,
    primary: BLUE,
    secondary: GREEN,
    tertiary: PURPLE,
    error: RED,
    outline: GREY62,
    outline_variant: GREY82,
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

pub fn lucius_light(okshell: OkShell) -> MatugenTheme {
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
