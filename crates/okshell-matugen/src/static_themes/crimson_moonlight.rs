use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors};

use palette::*;

#[allow(dead_code)]
mod palette {
    pub const BG: &str = "#0F0E0E";
    pub const BG_ALT: &str = "#1A1414";
    pub const FG: &str = "#F9F2F3";
    pub const CLOUD0: &str = "#201C1C";
    pub const CLOUD1: &str = "#FCA2AE";
    pub const CLOUD2: &str = "#E15774";
    pub const CLOUD3: &str = "#BC969A";
    pub const CLOUD4: &str = "#714E75";
    pub const CLOUD6: &str = "#E9BFC4";
    pub const CLOUD7: &str = "#F9F1F2";
    pub const CLOUD8: &str = "#796769";
    pub const CLOUD9: &str = "#DD5571";
    pub const CLOUD10: &str = "#D19299";
    pub const CLOUD12: &str = "#B96A76";
    pub const CLOUD13: &str = "#473234";
    pub const CLOUD14: &str = "#AB9295";
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BG,
    on_surface: FG,
    on_surface_variant: CLOUD14,
    primary: CLOUD2,
    secondary: CLOUD1,
    tertiary: CLOUD4,
    error: CLOUD9,
    outline: CLOUD8,
    outline_variant: CLOUD0,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CLOUD9,
    orange: CLOUD2,
    yellow: CLOUD1,
    green: CLOUD3,
    cyan: CLOUD10,
    blue: CLOUD12,
    purple: CLOUD4,
    brown: CLOUD13,
};

pub fn crimson_moonlight(okshell: OkShell) -> MatugenTheme {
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
