use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    INK = "#101318",
    CHARCOAL = "#161B22",
    SLATE = "#2B3040",
    STEEL = "#98A0AE",
    SILVER = "#C6CED8",
    PAPER = "#EAEFF5",
    VERMILION = "#E37B66",
    TERRACOTTA = "#CB886D",
    OCHRE = "#E0A568",
    AMBER = "#E7A46F",
    TEAL = "#789FA2",
    SAGE = "#809D9E",
    DUSK = "#8999AA",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: INK,
    on_surface: PAPER,
    on_surface_variant: SILVER,
    primary: VERMILION,
    secondary: OCHRE,
    tertiary: SAGE,
    error: TERRACOTTA,
    outline: STEEL,
    outline_variant: SLATE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: TERRACOTTA,
    orange: OCHRE,
    yellow: AMBER,
    green: TEAL,
    cyan: SAGE,
    blue: VERMILION,
    purple: DUSK,
    brown: OCHRE,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
