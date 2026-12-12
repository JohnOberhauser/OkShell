use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    MIDNIGHT = "#18191F",
    ASPHALT = "#2A2B32",
    GRID = "#343640",
    STEEL = "#484953",
    HAZE = "#6C6C83",
    VAPOR = "#8B8BAC",
    MIST = "#A1A1BF",
    PERIWINKLE = "#BFBFDE",
    CHROME = "#C4C4D6",
    NEON = "#FF536C",
    SALMON = "#FF8189",
    TANGERINE = "#FFA367",
    GOLD = "#FFC346",
    LEMON = "#FFFF99",
    LASER_BLUE = "#7F9FFF",
    ULTRAVIOLET = "#C080FF",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: MIDNIGHT,
    on_surface: CHROME,
    on_surface_variant: CHROME,
    primary: NEON,
    secondary: LASER_BLUE,
    tertiary: ULTRAVIOLET,
    error: NEON,
    outline: STEEL,
    outline_variant: GRID,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: NEON,
    orange: SALMON,
    yellow: ULTRAVIOLET,
    green: LASER_BLUE,
    cyan: GOLD,
    blue: LEMON,
    purple: TANGERINE,
    brown: PERIWINKLE,
};

pub fn synthwave84(okshell: OkShell) -> MatugenTheme {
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
