use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const ROSEWATER: &str = "#F2D5CF";
    pub const FLAMINGO: &str = "#EEBEBE";
    pub const PINK: &str = "#F4B8E4";
    pub const MAUVE: &str = "#CA9EE6";
    pub const RED: &str = "#E78284";
    pub const MAROON: &str = "#EA999C";
    pub const PEACH: &str = "#EF9F76";
    pub const YELLOW: &str = "#E5C890";
    pub const GREEN: &str = "#A6D189";
    pub const TEAL: &str = "#81C8BE";
    pub const SKY: &str = "#99D1DB";
    pub const SAPPHIRE: &str = "#85C1DC";
    pub const BLUE: &str = "#8CAAEE";
    pub const LAVENDER: &str = "#BABBF1";
    pub const TEXT: &str = "#C6D0F5";
    pub const SUBTEXT1: &str = "#B5BFE2";
    pub const SUBTEXT0: &str = "#A5ADCE";
    pub const OVERLAY2: &str = "#949CBB";
    pub const OVERLAY1: &str = "#838BA7";
    pub const OVERLAY0: &str = "#737994";
    pub const SURFACE2: &str = "#626880";
    pub const SURFACE1: &str = "#51576D";
    pub const SURFACE0: &str = "#414559";
    pub const BASE: &str = "#303446";
    pub const MANTLE: &str = "#292C3C";
    pub const CRUST: &str = "#232634";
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
