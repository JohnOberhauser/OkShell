use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    SPACE = "#0F111B",
    SPACE2 = "#16172D",
    SPACE3 = "#1B1C36",
    SELECTION = "#30365F",
    COMMENT = "#686F9A",
    GREY = "#818596",
    FG_DIM = "#C1C3CC",
    FG = "#ECF0C1",
    WHITE = "#FFFFFF",
    RED = "#E33400",
    ORANGE = "#E39400",
    YELLOW = "#F2CE00",
    GREEN = "#5CCC96",
    CYAN = "#00A3CC",
    PURPLE = "#7A5CCC",
    LAVENDER = "#B3A1E6",
    PINK = "#CE6F8F",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: SPACE,
    on_surface: FG,
    on_surface_variant: FG_DIM,
    primary: LAVENDER,
    secondary: GREEN,
    tertiary: CYAN,
    error: RED,
    outline: COMMENT,
    outline_variant: SELECTION,
    container_tint: Some(SELECTION),
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: ORANGE,
    yellow: YELLOW,
    green: GREEN,
    cyan: CYAN,
    blue: PURPLE,
    purple: LAVENDER,
    brown: PINK,
};

pub fn space_duck(okshell: OkShell) -> MatugenTheme {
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
