use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles, theme_palette};

theme_palette! {
    BASE = "#FAF4ED",
    SURFACE = "#FFFAF3",
    OVERLAY = "#F2E9E1",
    MUTED = "#9893A5",
    SUBTLE = "#797593",
    TEXT = "#575279",
    LOVE = "#B4637A",
    GOLD = "#EA9D34",
    ROSE = "#D7827E",
    PINE = "#286983",
    FOAM = "#56949F",
    IRIS = "#907AA9",
    HIGHLIGHT_LOW = "#F4EDE8",
    HIGHLIGHT_MED = "#DFDAD9",
    HIGHLIGHT_HIGH = "#CECACD",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: BASE,
    on_surface: TEXT,
    on_surface_variant: SUBTLE,
    primary: IRIS,
    secondary: FOAM,
    tertiary: ROSE,
    error: LOVE,
    outline: MUTED,
    outline_variant: HIGHLIGHT_MED,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: LOVE,
    orange: GOLD,
    yellow: ROSE,
    green: PINE,
    cyan: FOAM,
    blue: IRIS,
    purple: IRIS,
    brown: LOVE,
};

pub const THEME: StaticTheme = StaticTheme {
    roles: ROLES,
    hues: HUES,
    palette: palette::ALL,
};
