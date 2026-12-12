use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG_DIM = "#1E2326",
    BG0 = "#272E33",
    BG1 = "#2E383C",
    BG2 = "#374145",
    BG3 = "#414B50",
    BG4 = "#495156",
    BG5 = "#4F5B58",
    BG_VISUAL = "#4C3743",
    BG_RED = "#493B40",
    BG_YELLOW = "#45443C",
    BG_GREEN = "#3C4841",
    BG_BLUE = "#384B55",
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

pub fn everforest_dark_hard(okshell: OkShell) -> MatugenTheme {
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
