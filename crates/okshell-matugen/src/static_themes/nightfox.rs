use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BG0 = "#131A24",
    BG1 = "#192330",
    BG2 = "#212E3F",
    BG3 = "#29394F",
    BG4 = "#39506D",
    SEL0 = "#2B3B51",
    SEL1 = "#3C5372",
    COMMENT = "#738091",
    FG3 = "#71839B",
    FG2 = "#AEAFB0",
    FG1 = "#CDCECF",
    FG0 = "#D6D6D7",
    BLACK = "#393B44",
    WHITE = "#DFDFE0",
    RED = "#C94F6D",
    ORANGE = "#F4A261",
    YELLOW = "#DBC074",
    GREEN = "#81B29A",
    CYAN = "#63CDCF",
    LIGHT_CYAN = "#72EBED",
    BLUE = "#719CD6",
    LIGHT_BLUE = "#7FB1F1",
    MAGENTA = "#9D79D6",
    LIGHT_MAGENTA = "#B48BF5",
    PINK = "#D67AD2",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG1,
    on_surface: FG1,
    on_surface_variant: FG2,
    primary: BLUE,
    secondary: MAGENTA,
    tertiary: CYAN,
    error: RED,
    outline: BG4,
    outline_variant: BG3,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: BLUE,
    purple: MAGENTA,
    brown: PINK,
};

pub fn nightfox(okshell: OkShell) -> MatugenTheme {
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
