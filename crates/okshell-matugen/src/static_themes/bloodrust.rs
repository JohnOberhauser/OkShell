use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const STORM: &str = "#1F2932";
    pub const DEEP: &str = "#222E38";
    pub const HARBOR: &str = "#25323D";
    pub const DUSK: &str = "#293642";
    pub const SLATE: &str = "#2C3A47";
    pub const BASIN: &str = "#2F3E4C";
    pub const ASH: &str = "#AFB3BD";
    pub const BLOOD: &str = "#7C545F";
    pub const RUST: &str = "#5E4D52";
    pub const OLIVE: &str = "#7C7C54";
    pub const MOSS: &str = "#547C71";
    pub const TEAL: &str = "#54737C";
    pub const PLUM: &str = "#72547C";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: STORM,
    on_surface: ASH,
    on_surface_variant: ASH,
    primary: BLOOD,
    secondary: TEAL,
    tertiary: MOSS,
    error: BLOOD,
    outline: BASIN,
    outline_variant: SLATE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: BLOOD,
    orange: RUST,
    yellow: OLIVE,
    green: MOSS,
    cyan: TEAL,
    blue: TEAL,
    purple: PLUM,
    brown: BLOOD,
};

pub fn blood_rust(okshell: OkShell) -> MatugenTheme {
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
