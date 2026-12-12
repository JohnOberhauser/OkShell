use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    NIGHT_SKY = "#0C0E11",
    DEEP_NIGHT = "#121519",
    TWILIGHT = "#1C2128",
    DUSK = "#38414F",
    EVENING = "#52677C",
    SILVER_MIST = "#8295A9",
    STARLIGHT = "#D0EBEE",
    GARNET = "#733447",
    AMBER = "#C78C56",
    TEAL = "#257B76",
    AMETHYST = "#665276",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT_SKY,
    on_surface: STARLIGHT,
    on_surface_variant: STARLIGHT,
    primary: EVENING,
    secondary: AMETHYST,
    tertiary: TEAL,
    error: GARNET,
    outline: SILVER_MIST,
    outline_variant: DUSK,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: GARNET,
    orange: AMBER,
    yellow: AMBER,
    green: TEAL,
    cyan: TEAL,
    blue: EVENING,
    purple: AMETHYST,
    brown: GARNET,
};

pub fn varda(okshell: OkShell) -> MatugenTheme {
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
