use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BG: &str = "#111113";
    pub const BG_ALT: &str = "#1A1A1F";
    pub const FG: &str = "#E4DCEC";
    pub const CLOUD0: &str = "#222827";
    pub const CLOUD1: &str = "#D5A8E4";
    pub const CLOUD2: &str = "#9C75DD";
    pub const CLOUD4: &str = "#654A96";
    pub const CLOUD7: &str = "#E6EBE5";
    pub const CLOUD8: &str = "#5D6F74";
    pub const CLOUD9: &str = "#CD749C";
    pub const CLOUD10: &str = "#63B0B0";
    pub const CLOUD11: &str = "#C0C0DD";
    pub const CLOUD12: &str = "#5786BC";
    pub const CLOUD13: &str = "#3F3442";
    pub const CLOUD14: &str = "#849DA2";
    pub const CLOUD15: &str = "#D9D6CF";
    pub const ICE: &str = "#A9D1DF";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG,
    on_surface_variant: CLOUD14,
    primary: CLOUD2,
    secondary: CLOUD10,
    tertiary: CLOUD12,
    error: CLOUD9,
    outline: CLOUD8,
    outline_variant: CLOUD0,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CLOUD9,
    orange: CLOUD1,
    yellow: CLOUD11,
    green: CLOUD2,
    cyan: CLOUD10,
    blue: CLOUD12,
    purple: CLOUD4,
    brown: CLOUD13,
};

pub fn boo(okshell: OkShell) -> MatugenTheme {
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
