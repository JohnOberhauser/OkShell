use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    VOID = "#0A0A0A",
    ONYX = "#141416",
    GRAPHITE = "#322F3B",
    SLATE = "#485362",
    PEWTER = "#5A676B",
    FROST = "#C8DCDC",
    MIST = "#D2D9DB",
    ICE = "#C4D8E2",
    CRIMSON = "#D35F5F",
    POWDER = "#A9D1D7",
    MINT = "#8FECD5",
    CELESTE = "#ADF0E9",
    TURQUOISE = "#75DDDD",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: VOID,
    on_surface: FROST,
    on_surface_variant: POWDER,
    primary: CELESTE,
    secondary: MINT,
    tertiary: POWDER,
    error: CRIMSON,
    outline: SLATE,
    outline_variant: GRAPHITE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CRIMSON,
    orange: POWDER,
    yellow: ICE,
    green: MINT,
    cyan: CELESTE,
    blue: TURQUOISE,
    purple: POWDER,
    brown: CRIMSON,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
