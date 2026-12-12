use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BACKGROUND = "#212337",
    CURRENT_LINE = "#323449",
    BORDER = "#3D4060",
    FOREGROUND = "#EBFAFA",
    COMMENT = "#7081D0",
    CYAN = "#04D1F9",
    GREEN = "#37F499",
    ORANGE = "#F7C67F",
    PINK = "#F265B5",
    PURPLE = "#A48CF2",
    RED = "#F16C75",
    YELLOW = "#F1FC79",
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
