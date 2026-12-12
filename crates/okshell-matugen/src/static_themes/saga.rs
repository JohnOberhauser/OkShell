use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    NIGHT = "#05080A",
    OBSIDIAN = "#0E1216",
    SLATE = "#1A1E22",
    STEEL = "#2A2E34",
    ASH = "#4B4C4D",
    SNOW = "#FFF6FF",
    LILAC = "#F3CEFF",
    LAVENDER = "#DFBAFF",
    CANDY = "#FFC2DF",
    ROSE = "#FFAECB",
    BLOSSOM = "#FF9FBC",
    PEACH = "#FFC79B",
    BUTTER = "#FFF6C3",
    MINT = "#BAF7B5",
    AQUA = "#B2FFF3",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT,
    on_surface: SNOW,
    on_surface_variant: LILAC,
    primary: AQUA,
    secondary: LAVENDER,
    tertiary: BLOSSOM,
    error: BLOSSOM,
    outline: ASH,
    outline_variant: STEEL,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: BLOSSOM,
    orange: PEACH,
    yellow: BUTTER,
    green: MINT,
    cyan: AQUA,
    blue: LAVENDER,
    purple: LILAC,
    brown: ROSE,
};

pub fn saga(okshell: OkShell) -> MatugenTheme {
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
