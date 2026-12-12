use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG_DIM = "#E5DFC5",
    BG0 = "#F3EAD3",
    BG1 = "#EAE4CA",
    BG2 = "#E5DFC5",
    BG3 = "#DDD8BE",
    BG4 = "#D8D3BA",
    BG5 = "#B9C0AB",
    BG_VISUAL = "#E1E4BD",
    BG_RED = "#FADBD0",
    BG_YELLOW = "#F1E4C5",
    BG_GREEN = "#E5E6C5",
    BG_BLUE = "#E1E7DD",
    FG = "#5C6A72",
    RED = "#F85552",
    ORANGE = "#F57D26",
    YELLOW = "#DFA000",
    GREEN = "#8DA101",
    AQUA = "#35A77C",
    BLUE = "#3A94C5",
    PURPLE = "#DF69BA",
    GREY0 = "#A6B0A0",
    GREY1 = "#939F91",
    GREY2 = "#829181",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: BG0,
    on_surface: FG,
    on_surface_variant: GREY2,
    primary: GREEN,
    secondary: BLUE,
    tertiary: AQUA,
    error: RED,
    outline: GREY0,
    outline_variant: BG3,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: AQUA,
    blue: BLUE,
    purple: PURPLE,
    brown: RED,
};

pub fn everforest_light_soft(okshell: OkShell) -> MatugenTheme {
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
