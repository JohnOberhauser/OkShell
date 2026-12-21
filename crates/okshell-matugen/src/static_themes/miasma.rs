use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    MIRE = "#222222",
    PEAT = "#2C2C2C",
    SILT = "#3A3A3A",
    FOG = "#666666",
    LICHEN = "#A8A895",
    MIST = "#C2C2B0",
    STRAW = "#D7C483",
    BARK = "#685742",
    RUST = "#B36D43",
    COPPER = "#BB7744",
    OCHRE = "#C9A554",
    OLIVE = "#78824B",
    MOSS = "#5F875F",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: MIRE,
    on_surface: MIST,
    on_surface_variant: LICHEN,
    primary: MOSS,
    secondary: OCHRE,
    tertiary: COPPER,
    error: BARK,
    outline: FOG,
    outline_variant: SILT,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: BARK,
    orange: RUST,
    yellow: OCHRE,
    green: MOSS,
    cyan: OLIVE,
    blue: COPPER,
    purple: COPPER,
    brown: BARK,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
