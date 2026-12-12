use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    ROSEWATER = "#F5E0DC",
    FLAMINGO = "#F2CDCD",
    PINK = "#F5C2E7",
    MAUVE = "#CBA6F7",
    RED = "#F38BA8",
    MAROON = "#EBA0AC",
    PEACH = "#FAB387",
    YELLOW = "#F9E2AF",
    GREEN = "#A6E3A1",
    TEAL = "#94E2D5",
    SKY = "#89DCEB",
    SAPPHIRE = "#74C7EC",
    BLUE = "#89B4FA",
    LAVENDER = "#B4BEFE",
    TEXT = "#CDD6F4",
    SUBTEXT1 = "#BAC2DE",
    SUBTEXT0 = "#A6ADC8",
    OVERLAY2 = "#9399B2",
    OVERLAY1 = "#7F849C",
    OVERLAY0 = "#6C7086",
    SURFACE2 = "#585B70",
    SURFACE1 = "#45475A",
    SURFACE0 = "#313244",
    BASE = "#1E1E2E",
    MANTLE = "#181825",
    CRUST = "#11111B",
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

pub fn catppuccin_mocha(okshell: OkShell) -> MatugenTheme {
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
