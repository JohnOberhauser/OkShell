use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    TERMINAL = "#0B0C16",
    GRID = "#1F2245",
    GHOST = "#6A6E95",
    ICE = "#85E1FB",
    PHOSPHOR = "#DDF7FF",
    SIGNAL = "#4FE88F",
    NEON = "#50F872",
    MATRIX = "#85FF9D",
    CIRCUIT = "#50F7D4",
    PULSE = "#7CF8F7",
    GLOW = "#A4FFEC",
    CIPHER = "#829DD4",
    STATIC = "#86A7DF",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: TERMINAL,
    on_surface: PHOSPHOR,
    on_surface_variant: ICE,
    primary: SIGNAL,
    secondary: PULSE,
    tertiary: CIPHER,
    error: NEON,
    outline: GHOST,
    outline_variant: GRID,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: NEON,
    orange: MATRIX,
    yellow: CIRCUIT,
    green: SIGNAL,
    cyan: PULSE,
    blue: CIPHER,
    purple: STATIC,
    brown: GLOW,
};

pub fn hackerman(okshell: OkShell) -> MatugenTheme {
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
