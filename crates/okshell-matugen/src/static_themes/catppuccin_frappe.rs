use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    ROSEWATER = "#F2D5CF",
    FLAMINGO = "#EEBEBE",
    PINK = "#F4B8E4",
    MAUVE = "#CA9EE6",
    RED = "#E78284",
    MAROON = "#EA999C",
    PEACH = "#EF9F76",
    YELLOW = "#E5C890",
    GREEN = "#A6D189",
    TEAL = "#81C8BE",
    SKY = "#99D1DB",
    SAPPHIRE = "#85C1DC",
    BLUE = "#8CAAEE",
    LAVENDER = "#BABBF1",
    TEXT = "#C6D0F5",
    SUBTEXT1 = "#B5BFE2",
    SUBTEXT0 = "#A5ADCE",
    OVERLAY2 = "#949CBB",
    OVERLAY1 = "#838BA7",
    OVERLAY0 = "#737994",
    SURFACE2 = "#626880",
    SURFACE1 = "#51576D",
    SURFACE0 = "#414559",
    BASE = "#303446",
    MANTLE = "#292C3C",
    CRUST = "#232634",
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

pub fn catppuccin_frappe(okshell: OkShell) -> MatugenTheme {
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
