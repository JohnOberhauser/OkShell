use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    ROSEWATER = "#DC8A78",
    FLAMINGO = "#DD7878",
    PINK = "#EA76CB",
    MAUVE = "#8839EF",
    RED = "#D20F39",
    MAROON = "#E64553",
    PEACH = "#FE640B",
    YELLOW = "#DF8E1D",
    GREEN = "#40A02B",
    TEAL = "#179299",
    SKY = "#04A5E5",
    SAPPHIRE = "#209FB5",
    BLUE = "#1E66F5",
    LAVENDER = "#7287FD",
    TEXT = "#4C4F69",
    SUBTEXT1 = "#5C5F77",
    SUBTEXT0 = "#6C6F85",
    OVERLAY2 = "#7C7F93",
    OVERLAY1 = "#8C8FA1",
    OVERLAY0 = "#9CA0B0",
    SURFACE2 = "#ACB0BE",
    SURFACE1 = "#BCC0CC",
    SURFACE0 = "#CCD0DA",
    BASE = "#EFF1F5",
    MANTLE = "#E6E9EF",
    CRUST = "#DCE0E8",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: BASE,
    on_surface: TEXT,
    on_surface_variant: SUBTEXT1,
    primary: LAVENDER,
    secondary: FLAMINGO,
    tertiary: TEAL,
    error: RED,
    outline: SUBTEXT0,
    outline_variant: OVERLAY0,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: PEACH,
    yellow: YELLOW,
    green: GREEN,
    cyan: TEAL,
    blue: BLUE,
    purple: MAUVE,
    brown: FLAMINGO,
};

pub fn catppuccin_latte(okshell: OkShell) -> MatugenTheme {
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
