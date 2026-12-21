use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    NORD0 = "#2E3440",
    NORD1 = "#3B4252",
    NORD2 = "#434C5E",
    NORD3 = "#4C566A",
    NORD4 = "#D8DEE9",
    NORD5 = "#E5E9F0",
    NORD6 = "#ECEFF4",
    NORD7 = "#8FBCBB",
    NORD8 = "#88C0D0",
    NORD9 = "#81A1C1",
    NORD10 = "#5E81AC",
    NORD11 = "#BF616A",
    NORD12 = "#D08770",
    NORD13 = "#EBCB8B",
    NORD14 = "#A3BE8C",
    NORD15 = "#B48EAD",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: NORD6,
    on_surface: NORD0,
    on_surface_variant: NORD3,
    primary: NORD10,
    secondary: NORD9,
    tertiary: NORD7,
    error: NORD11,
    outline: NORD3,
    outline_variant: NORD4,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: NORD11,
    orange: NORD12,
    yellow: NORD13,
    green: NORD14,
    cyan: NORD7,
    blue: NORD10,
    purple: NORD15,
    brown: NORD11,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
