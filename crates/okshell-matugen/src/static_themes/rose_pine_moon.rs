use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BASE = "#232136",
    SURFACE = "#2A273F",
    OVERLAY = "#393552",
    MUTED = "#6E6A86",
    SUBTLE = "#908CAA",
    TEXT = "#E0DEF4",
    LOVE = "#EB6F92",
    GOLD = "#F6C177",
    ROSE = "#EA9A97",
    PINE = "#3E8FB0",
    FOAM = "#9CCFD8",
    IRIS = "#C4A7E7",
    HIGHLIGHT_LOW = "#2A283E",
    HIGHLIGHT_MED = "#44415A",
    HIGHLIGHT_HIGH = "#56526E",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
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

pub fn rose_pine_moon(okshell: OkShell) -> MatugenTheme {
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
