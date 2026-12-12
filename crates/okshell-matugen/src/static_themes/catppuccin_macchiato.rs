use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    ROSEWATER = "#F4DBD6",
    FLAMINGO = "#F0C6C6",
    PINK = "#F5BDE6",
    MAUVE = "#C6A0F6",
    RED = "#ED8796",
    MAROON = "#EE99A0",
    PEACH = "#F5A97F",
    YELLOW = "#EED49F",
    GREEN = "#A6DA95",
    TEAL = "#8BD5CA",
    SKY = "#91D7E3",
    SAPPHIRE = "#7DC4E4",
    BLUE = "#8AADF4",
    LAVENDER = "#B7BDF8",
    TEXT = "#CAD3F5",
    SUBTEXT1 = "#B8C0E0",
    SUBTEXT0 = "#A5ADCB",
    OVERLAY2 = "#939AB7",
    OVERLAY1 = "#8087A2",
    OVERLAY0 = "#6E738D",
    SURFACE2 = "#5B6078",
    SURFACE1 = "#494D64",
    SURFACE0 = "#363A4F",
    BASE = "#24273A",
    MANTLE = "#1E2030",
    CRUST = "#181926",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BASE,
    on_surface: TEXT,
    on_surface_variant: SUBTEXT1,
    primary: LAVENDER,
    secondary: FLAMINGO,
    tertiary: TEAL,
    error: RED,
    outline: SUBTEXT0,
    outline_variant: OVERLAY0,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: RED,
    orange: PEACH,
    yellow: YELLOW,
    green: GREEN,
    cyan: TEAL,
    blue: BLUE,
    purple: MAUVE,
    brown: FLAMINGO,
};

pub fn catppuccin_macchiato(okshell: OkShell) -> MatugenTheme {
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
