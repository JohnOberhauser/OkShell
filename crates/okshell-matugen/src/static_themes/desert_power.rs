use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    NIGHT = "#11100F",
    CAVE = "#161413",
    BASALT = "#1A1817",
    FLINT = "#1E1C1B",
    STONE = "#22201E",
    ROCK = "#33302D",
    ASH = "#55504D",
    DUST = "#A1A09F",
    SPICE = "#B5745A",
    SAND = "#AF8F6B",
    SAGE = "#9EA886",
    OASIS = "#385752",
    MIRAGE = "#8EBABB",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT,
    on_surface: DUST,
    on_surface_variant: DUST,
    primary: ASH,
    secondary: MIRAGE,
    tertiary: SAND,
    error: SPICE,
    outline: ROCK,
    outline_variant: STONE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: SPICE,
    orange: SAND,
    yellow: SAGE,
    green: OASIS,
    cyan: MIRAGE,
    blue: ASH,
    purple: ASH,
    brown: SPICE,
};

pub fn desert_power(okshell: OkShell) -> MatugenTheme {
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
