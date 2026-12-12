use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    ABYSS = "#060B1E",
    MIDNIGHT = "#0E1530",
    DUSK = "#3C486D",
    TWILIGHT = "#6D7DB6",
    HAZE = "#A3BFD1",
    MIST = "#DFEAF0",
    PEACH = "#FFCEAD",
    LAVENDER = "#C2C4F0",
    PERIWINKLE = "#7D82D9",
    ORCHID = "#C89DC1",
    PETAL = "#EAD7E7",
    BLUSH = "#FAAAA9",
    EMBER = "#ED5B5A",
    TANGERINE = "#F99957",
    GOLD = "#E9BB4F",
    SAGE = "#92A593",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: ABYSS,
    on_surface: PEACH,
    on_surface_variant: HAZE,
    primary: PERIWINKLE,
    secondary: PEACH,
    tertiary: ORCHID,
    error: EMBER,
    outline: TWILIGHT,
    outline_variant: DUSK,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: EMBER,
    orange: TANGERINE,
    yellow: GOLD,
    green: SAGE,
    cyan: HAZE,
    blue: PERIWINKLE,
    purple: ORCHID,
    brown: BLUSH,
};

pub fn ethereal(okshell: OkShell) -> MatugenTheme {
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
