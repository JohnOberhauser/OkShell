use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    BG = "#E6E7ED",
    BG_DARK = "#D5D6DB",
    BG_DARKER = "#C4C5CA",
    COMMENT = "#6C6E75",
    FG_DIM = "#40434F",
    FG = "#343B58",
    RED = "#8C4351",
    ORANGE = "#965027",
    YELLOW = "#8F5E15",
    GREEN = "#385F0D",
    TEAL = "#33635C",
    BLUE = "#2959AA",
    PURPLE = "#5A3E8E",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: BG,
    on_surface: FG,
    on_surface_variant: FG_DIM,
    primary: BLUE,
    secondary: PURPLE,
    tertiary: TEAL,
    error: RED,
    outline: COMMENT,
    outline_variant: BG_DARKER,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: TEAL,
    blue: BLUE,
    purple: PURPLE,
    brown: RED,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
