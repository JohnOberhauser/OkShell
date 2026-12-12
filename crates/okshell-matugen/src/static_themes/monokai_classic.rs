use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    DARK2 = "#19181A",
    DARK1 = "#221F22",
    BACKGROUND = "#2D2A2E",
    DIMMED5 = "#403E41",
    DIMMED4 = "#5B595C",
    DIMMED3 = "#727072",
    DIMMED2 = "#939293",
    DIMMED1 = "#C1C0C0",
    TEXT = "#FCFCFA",
    RED = "#FF6188",
    ORANGE = "#FC9867",
    YELLOW = "#FFD866",
    GREEN = "#A9DC76",
    BLUE = "#78DCE8",
    PURPLE = "#AB9DF2",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: DARK1,
    on_surface: TEXT,
    on_surface_variant: DIMMED2,
    primary: GREEN,
    secondary: YELLOW,
    tertiary: PURPLE,
    error: RED,
    outline: DIMMED3,
    outline_variant: DIMMED4,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: BLUE,
    blue: GREEN,
    purple: PURPLE,
    brown: ORANGE,
};

pub fn monokai_classic(okshell: OkShell) -> MatugenTheme {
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
