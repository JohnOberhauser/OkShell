use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    DARK0_HARD = "#1D2021",
    DARK0 = "#282828",
    DARK0_SOFT = "#32302F",
    DARK1 = "#3C3836",
    DARK2 = "#504945",
    DARK3 = "#665C54",
    DARK4 = "#7C6F64",
    GRAY = "#928374",
    LIGHT4 = "#A89984",
    LIGHT3 = "#BDAE93",
    LIGHT2 = "#D5C4A1",
    LIGHT1 = "#EBDBB2",
    LIGHT0_SOFT = "#F2E5BC",
    LIGHT0 = "#FBF1C7",
    LIGHT0_HARD = "#F9F5D7",
    BRIGHT_RED = "#FB4934",
    BRIGHT_GREEN = "#B8BB26",
    BRIGHT_YELLOW = "#FABD2F",
    BRIGHT_BLUE = "#83A598",
    BRIGHT_PURPLE = "#D3869B",
    BRIGHT_AQUA = "#8EC07C",
    BRIGHT_ORANGE = "#FE8019",
    NEUTRAL_RED = "#CC241D",
    NEUTRAL_GREEN = "#98971A",
    NEUTRAL_YELLOW = "#D79921",
    NEUTRAL_BLUE = "#458588",
    NEUTRAL_PURPLE = "#B16286",
    NEUTRAL_AQUA = "#689D6A",
    NEUTRAL_ORANGE = "#D65D0E",
    FADED_RED = "#9D0006",
    FADED_GREEN = "#79740E",
    FADED_YELLOW = "#B57614",
    FADED_BLUE = "#076678",
    FADED_PURPLE = "#8F3F71",
    FADED_AQUA = "#427B58",
    FADED_ORANGE = "#AF3A03",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: DARK0_SOFT,
    on_surface: LIGHT1,
    on_surface_variant: LIGHT2,
    primary: BRIGHT_BLUE,
    secondary: BRIGHT_GREEN,
    tertiary: BRIGHT_AQUA,
    error: BRIGHT_RED,
    outline: GRAY,
    outline_variant: DARK2,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: BRIGHT_RED,
    orange: BRIGHT_ORANGE,
    yellow: BRIGHT_YELLOW,
    green: BRIGHT_GREEN,
    cyan: BRIGHT_AQUA,
    blue: BRIGHT_BLUE,
    purple: BRIGHT_PURPLE,
    brown: BRIGHT_RED,
};

pub fn gruvbox_dark_soft(okshell: OkShell) -> MatugenTheme {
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
