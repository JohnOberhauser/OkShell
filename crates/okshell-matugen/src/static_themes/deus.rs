use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG = "#2C323B",
    BG_DARK = "#242A32",
    GREY = "#666666",
    GREY_DIM = "#42464C",
    FG_DIM = "#BABABA",
    FG = "#EAEAEA",
    WHITE = "#FFFFFF",
    RED = "#D54E53",
    BRIGHT_RED = "#EC3E45",
    ORANGE = "#EDBF69",
    YELLOW = "#E5C07B",
    GREEN = "#98C379",
    BRIGHT_GREEN = "#90C966",
    AQUA = "#70C0BA",
    BLUE = "#83A598",
    PURPLE = "#C678DD",
    BRIGHT_PURPLE = "#C858E9",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG,
    on_surface_variant: FG_DIM,
    primary: AQUA,
    secondary: GREEN,
    tertiary: PURPLE,
    error: RED,
    outline: GREY,
    outline_variant: GREY_DIM,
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
    brown: BRIGHT_RED,
};

pub fn deus(okshell: OkShell) -> MatugenTheme {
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
