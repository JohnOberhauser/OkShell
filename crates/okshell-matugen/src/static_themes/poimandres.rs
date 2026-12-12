use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BACKGROUND3 = "#171922",
    BACKGROUND2 = "#1B1E28",
    BACKGROUND1 = "#303340",
    BLUE_GRAY3 = "#506477",
    BLUE_GRAY2 = "#767C9D",
    BLUE_GRAY1 = "#A6ACCD",
    TEXT = "#E4F0FB",
    WHITE = "#FFFFFF",
    YELLOW = "#FFFAC2",
    TEAL1 = "#5DE4C7",
    TEAL2 = "#5FB3A1",
    TEAL3 = "#42675A",
    BLUE1 = "#89DDFF",
    BLUE2 = "#ADD7FF",
    BLUE3 = "#91B4D5",
    BLUE4 = "#7390AA",
    PINK1 = "#FAE4FC",
    PINK2 = "#FCC5E9",
    PINK3 = "#D0679D",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BACKGROUND2,
    on_surface: TEXT,
    on_surface_variant: BLUE_GRAY1,
    primary: BLUE2,
    secondary: TEAL1,
    tertiary: PINK2,
    error: PINK3,
    outline: BLUE_GRAY2,
    outline_variant: BLUE_GRAY3,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: PINK3,
    orange: PINK1,
    yellow: YELLOW,
    green: TEAL1,
    cyan: BLUE1,
    blue: BLUE2,
    purple: PINK2,
    brown: TEAL2,
};

pub fn poimandres(okshell: OkShell) -> MatugenTheme {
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
