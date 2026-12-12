use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BASE03 = "#002B36",
    BASE02 = "#073642",
    BASE01 = "#586E75",
    BASE00 = "#657B83",
    BASE0 = "#839496",
    BASE1 = "#93A1A1",
    BASE2 = "#EEE8D5",
    BASE3 = "#FDF6E3",
    YELLOW = "#B58900",
    ORANGE = "#CB4B16",
    RED = "#DC322F",
    MAGENTA = "#D33682",
    VIOLET = "#6C71C4",
    BLUE = "#268BD2",
    CYAN = "#2AA198",
    GREEN = "#859900",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: BASE3,
    on_surface: BASE01,
    on_surface_variant: BASE00,
    primary: BLUE,
    secondary: CYAN,
    tertiary: YELLOW,
    error: RED,
    outline: BASE00,
    outline_variant: BASE1,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: BLUE,
    purple: VIOLET,
    brown: MAGENTA,
};

pub fn solarized_light(okshell: OkShell) -> MatugenTheme {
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
