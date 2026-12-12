use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BLACK = "#000000",
    DARK_BLUE = "#00008B",
    INDIGO = "#4B0082",
    TEAL = "#008080",
    SKY_BLUE = "#87CEEB",
    YELLOW = "#FFFF00",
    RED = "#FF0000",
    ORANGE = "#FFA500",
    LIGHT_PINK = "#FFB6C1",
    LIME = "#00FF00",
    CYAN = "#00FFFF",
    MAGENTA = "#FF00FF",
    ORANGE_RED = "#FF4500",
    DEEP_PINK = "#FF1493",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BLACK,
    on_surface: YELLOW,
    on_surface_variant: YELLOW,
    primary: CYAN,
    secondary: MAGENTA,
    tertiary: LIME,
    error: RED,
    outline: INDIGO,
    outline_variant: DARK_BLUE,
    container_tint: Some(DARK_BLUE),
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: LIGHT_PINK,
    green: LIME,
    cyan: CYAN,
    blue: CYAN,
    purple: MAGENTA,
    brown: ORANGE_RED,
};

pub fn cyberpunk(okshell: OkShell) -> MatugenTheme {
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
