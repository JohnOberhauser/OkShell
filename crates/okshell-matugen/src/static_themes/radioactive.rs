use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    BUNKER = "#1A1A14",
    LEAD = "#22221A",
    CONCRETE = "#282822",
    RUBBLE = "#424234",
    DUST = "#74745D",
    KHAKI = "#A2A284",
    DRAB = "#AEAE98",
    SANDBAG = "#A39778",
    BONE = "#D9D9CF",
    GLOW = "#DFDFA9",
    ISOTOPE = "#E3E3A8",
    URANIUM = "#BBBC57",
    RUST = "#A38C78",
    MUTANT = "#CD749C",
    PLASMA = "#7B6C97",
    DEEP_PLASMA = "#56417A",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: BUNKER,
    on_surface: BONE,
    on_surface_variant: KHAKI,
    primary: URANIUM,
    secondary: PLASMA,
    tertiary: ISOTOPE,
    error: MUTANT,
    outline: DUST,
    outline_variant: CONCRETE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: MUTANT,
    orange: RUST,
    yellow: ISOTOPE,
    green: DRAB,
    cyan: URANIUM,
    blue: PLASMA,
    purple: DEEP_PLASMA,
    brown: RUBBLE,
};

pub fn radioactive(okshell: OkShell) -> MatugenTheme {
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
