use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG_DIM = "#232A2E",
    BG0 = "#2D353B",
    BG1 = "#343F44",
    BG2 = "#3D484D",
    BG3 = "#475258",
    BG4 = "#4F585E",
    BG5 = "#56635F",
    BG_VISUAL = "#543A48",
    BG_RED = "#514045",
    BG_YELLOW = "#4D4C43",
    BG_GREEN = "#425047",
    BG_BLUE = "#3A515D",
    FG = "#D3C6AA",
    RED = "#E67E80",
    ORANGE = "#E69875",
    YELLOW = "#DBBC7F",
    GREEN = "#A7C080",
    AQUA = "#83C092",
    BLUE = "#7FBBB3",
    PURPLE = "#D699B6",
    GREY0 = "#7A8478",
    GREY1 = "#859289",
    GREY2 = "#9DA9A0",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG_DIM,
    on_surface: FG,
    on_surface_variant: GREY2,
    primary: GREEN,
    secondary: BLUE,
    tertiary: AQUA,
    error: RED,
    outline: GREY0,
    outline_variant: BG2,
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

pub fn everforest_dark_medium(okshell: OkShell) -> MatugenTheme {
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
