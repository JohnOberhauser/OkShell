use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG_DIM = "#EFEBD4",
    BG0 = "#FDF6E3",
    BG1 = "#F4F0D9",
    BG2 = "#EFEBD4",
    BG3 = "#E6E2CC",
    BG4 = "#E0DCC7",
    BG5 = "#BDC3AF",
    BG_VISUAL = "#EAEDC8",
    BG_RED = "#FDE3DA",
    BG_YELLOW = "#FAEDCD",
    BG_GREEN = "#F0F1D2",
    BG_BLUE = "#E9F0E9",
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

pub fn everforest_light_medium(okshell: OkShell) -> MatugenTheme {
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
