use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    DRAGON_BLACK0 = "#0D0C0C",
    DRAGON_BLACK1 = "#12120F",
    DRAGON_BLACK2 = "#1D1C19",
    DRAGON_BLACK3 = "#181616",
    DRAGON_BLACK4 = "#282727",
    DRAGON_BLACK5 = "#393836",
    DRAGON_BLACK6 = "#625E5A",
    DRAGON_WHITE = "#C5C9C5",
    DRAGON_GREEN = "#87A987",
    DRAGON_GREEN2 = "#8A9A7B",
    DRAGON_PINK = "#A292A3",
    DRAGON_ORANGE = "#B6927B",
    DRAGON_ORANGE2 = "#B98D7B",
    DRAGON_GRAY = "#A6A69C",
    DRAGON_GRAY2 = "#9E9B93",
    DRAGON_GRAY3 = "#7A8382",
    DRAGON_BLUE2 = "#8BA4B0",
    DRAGON_VIOLET = "#8992A7",
    DRAGON_RED = "#C4746E",
    DRAGON_AQUA = "#8EA4A2",
    DRAGON_ASH = "#737C73",
    DRAGON_TEAL = "#949FB5",
    DRAGON_YELLOW = "#C4B28A",
    OLD_WHITE = "#C8C093",
    SPRING_BLUE = "#7FB4CA",
    SAMURAI_RED = "#E82424",
    WAVE_RED = "#E46876",
    WAVE_BLUE1 = "#223249",
    WAVE_AQUA1 = "#6A9589",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: DRAGON_BLACK3,
    on_surface: DRAGON_WHITE,
    on_surface_variant: OLD_WHITE,
    primary: DRAGON_BLUE2,
    secondary: DRAGON_VIOLET,
    tertiary: DRAGON_AQUA,
    error: SAMURAI_RED,
    outline: DRAGON_GRAY3,
    outline_variant: DRAGON_BLACK6,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: DRAGON_RED,
    orange: DRAGON_ORANGE,
    yellow: DRAGON_YELLOW,
    green: DRAGON_GREEN2,
    cyan: DRAGON_AQUA,
    blue: DRAGON_BLUE2,
    purple: DRAGON_VIOLET,
    brown: DRAGON_PINK,
};

pub fn kanagawa_dragon(okshell: OkShell) -> MatugenTheme {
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
