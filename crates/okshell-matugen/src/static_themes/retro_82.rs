use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    MIDNIGHT = "#00172E",
    NAVY = "#0A2540",
    DEEP_TEAL = "#134E5A",
    TEAL = "#3F8F8A",
    PETROL = "#028391",
    SEAFOAM = "#8CBFB8",
    HAZE = "#A7C9C6",
    CREAM = "#F6DCAC",
    APRICOT = "#FAA968",
    TANGERINE = "#E97B3C",
    SUNSET = "#F85525",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: MIDNIGHT,
    on_surface: CREAM,
    on_surface_variant: HAZE,
    primary: APRICOT,
    secondary: PETROL,
    tertiary: SUNSET,
    error: SUNSET,
    outline: TEAL,
    outline_variant: DEEP_TEAL,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: SUNSET,
    orange: TANGERINE,
    yellow: APRICOT,
    green: PETROL,
    cyan: SEAFOAM,
    blue: TEAL,
    purple: APRICOT,
    brown: SUNSET,
};

pub fn retro_82(okshell: OkShell) -> MatugenTheme {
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
