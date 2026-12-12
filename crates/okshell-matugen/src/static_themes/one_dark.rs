use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    SHADOW = "#16181D",
    BG_DARK = "#1F2228",
    BG = "#282C34",
    BG_LIGHT = "#31363F",
    BG_LIGHTER = "#3A3F4B",
    COMMENT_GREY = "#5C6370",
    MUTED_GREY = "#636D83",
    SOFT_GREY = "#828997",
    FG = "#ABB2BF",
    LIGHT_RED = "#E06C75",
    DARK_RED = "#BE5046",
    DARK_YELLOW = "#D19A66",
    LIGHT_YELLOW = "#E5C07B",
    GREEN = "#98C379",
    CYAN = "#56B6C2",
    BLUE = "#61AFEF",
    ACCENT_BLUE = "#528BFF",
    MAGENTA = "#C678DD",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG,
    on_surface_variant: SOFT_GREY,
    primary: BLUE,
    secondary: MAGENTA,
    tertiary: CYAN,
    error: LIGHT_RED,
    outline: MUTED_GREY,
    outline_variant: COMMENT_GREY,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: LIGHT_RED,
    orange: DARK_YELLOW,
    yellow: LIGHT_YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: BLUE,
    purple: MAGENTA,
    brown: DARK_RED,
};

pub fn one_dark(okshell: OkShell) -> MatugenTheme {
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
