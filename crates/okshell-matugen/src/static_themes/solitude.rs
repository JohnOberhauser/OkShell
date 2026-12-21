use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    NIGHT = "#101315",
    SHADOW = "#1A1D1F",
    SLATE = "#343D41",
    GRANITE = "#565D60",
    PEWTER = "#798186",
    FOG = "#9FA5A9",
    MIST = "#A5AEB4",
    SILVER = "#A8ADB0",
    ASH = "#AEAEAE",
    LINEN = "#CACCCC",
    PALE = "#D9DBDC",
    SAND = "#C9C2B4",
    DRIFTWOOD = "#CBC2BE",
    EMBER = "#DE6145",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT,
    on_surface: LINEN,
    on_surface_variant: SILVER,
    primary: PEWTER,
    secondary: SILVER,
    tertiary: EMBER,
    error: EMBER,
    outline: GRANITE,
    outline_variant: SLATE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: EMBER,
    orange: SAND,
    yellow: PALE,
    green: FOG,
    cyan: MIST,
    blue: PEWTER,
    purple: ASH,
    brown: DRIFTWOOD,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
