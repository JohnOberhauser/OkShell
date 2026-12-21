use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    INK = "#13131D",
    INKWELL = "#1D1D2A",
    GRAPHITE = "#434353",
    PEWTER = "#A1A2A7",
    PAPER = "#C8C8C8",
    HAZE = "#BCBCD4",
    PERIWINKLE = "#7C7CA8",
    DENIM = "#919AB7",
    STEEL = "#A6B2C7",
    PINK = "#EA90A8",
    ROSE = "#D18BA2",
    BLUSH = "#F6BFCE",
    MAUVE = "#9F859F",
    HEATHER = "#BFADBF",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: INK,
    on_surface: PAPER,
    on_surface_variant: PEWTER,
    primary: PINK,
    secondary: PERIWINKLE,
    tertiary: MAUVE,
    error: PINK,
    outline: PERIWINKLE,
    outline_variant: GRAPHITE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: PINK,
    orange: ROSE,
    yellow: BLUSH,
    green: STEEL,
    cyan: DENIM,
    blue: PERIWINKLE,
    purple: MAUVE,
    brown: HEATHER,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
