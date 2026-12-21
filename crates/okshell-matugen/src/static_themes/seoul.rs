use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    CHARCOAL = "#333233",
    GRAPHITE = "#3F3F3F",
    SLATE = "#4B4B4B",
    PEWTER = "#565656",
    KHAKI = "#999872",
    PARCHMENT = "#DFDEBD",
    CLAY = "#9A7372",
    BRICK = "#BE7572",
    APRICOT = "#E19972",
    MUSTARD = "#DFBC72",
    SAGE = "#98BC99",
    SEAFOAM = "#98BCBD",
    PEONY = "#E17899",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: CHARCOAL,
    on_surface: PARCHMENT,
    on_surface_variant: PARCHMENT,
    primary: CLAY,
    secondary: SAGE,
    tertiary: SEAFOAM,
    error: BRICK,
    outline: PEWTER,
    outline_variant: SLATE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: BRICK,
    orange: APRICOT,
    yellow: MUSTARD,
    green: SAGE,
    cyan: SEAFOAM,
    blue: CLAY,
    purple: PEONY,
    brown: BRICK,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
