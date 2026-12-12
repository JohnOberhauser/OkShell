use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    STORM = "#1F2932",
    DEEP = "#222E38",
    HARBOR = "#25323D",
    DUSK = "#293642",
    SLATE = "#2C3A47",
    BASIN = "#2F3E4C",
    ASH = "#AFB3BD",
    BLOOD = "#7C545F",
    RUST = "#5E4D52",
    OLIVE = "#7C7C54",
    MOSS = "#547C71",
    TEAL = "#54737C",
    PLUM = "#72547C",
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
