use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG_DARK = "#1F2335",
    BG = "#24283B",
    BG_HIGHLIGHT = "#292E42",
    BG_SELECTION = "#343B58",
    FG_GUTTER = "#3B4261",
    TERMINAL_BLACK = "#414868",
    DARK3 = "#545C7E",
    COMMENT = "#565F89",
    DARK5 = "#737AA2",
    FG_DIM = "#9AA5CE",
    FG_DARK = "#A9B1D6",
    FG = "#C0CAF5",
    BLUE0 = "#3D59A1",
    BLUE = "#7AA2F7",
    CYAN = "#7DCFFF",
    BLUE1 = "#2AC3DE",
    BLUE2 = "#0DB9D7",
    BLUE5 = "#89DDFF",
    BLUE6 = "#B4F9F8",
    BLUE7 = "#394B70",
    MAGENTA = "#BB9AF7",
    MAGENTA2 = "#FF007C",
    PURPLE = "#9D7CD8",
    ORANGE = "#FF9E64",
    YELLOW = "#E0AF68",
    GREEN = "#9ECE6A",
    GREEN1 = "#73DACA",
    GREEN2 = "#41A6B5",
    TEAL = "#1ABC9C",
    RED = "#F7768E",
    RED1 = "#DB4B4B",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG_DARK,
    on_surface_variant: FG_DIM,
    primary: BLUE,
    secondary: MAGENTA,
    tertiary: GREEN1,
    error: RED,
    outline: FG_DIM,
    outline_variant: COMMENT,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: GREEN1,
    blue: BLUE,
    purple: MAGENTA,
    brown: RED,
};

pub fn tokyo_night_storm(okshell: OkShell) -> MatugenTheme {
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
