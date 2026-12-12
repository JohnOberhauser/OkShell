use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    TRENCH = "#1B2B34",
    DEPTHS = "#343D46",
    SLATE = "#4F5B66",
    PEBBLE = "#65737E",
    MIST = "#A7ADBA",
    SPRAY = "#C0C5CE",
    FOAM = "#CDD3DE",
    SURF = "#D8DEE9",
    CORAL = "#EC5F67",
    TANGERINE = "#F99157",
    SAND = "#FAC863",
    KELP = "#99C794",
    LAGOON = "#5FB3B3",
    TIDE = "#6699CC",
    ANEMONE = "#C594C5",
    DRIFTWOOD = "#AB7967",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: TRENCH,
    on_surface: SURF,
    on_surface_variant: SURF,
    primary: TIDE,
    secondary: LAGOON,
    tertiary: KELP,
    error: CORAL,
    outline: SLATE,
    outline_variant: DEPTHS,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CORAL,
    orange: TANGERINE,
    yellow: SAND,
    green: KELP,
    cyan: LAGOON,
    blue: TIDE,
    purple: ANEMONE,
    brown: DRIFTWOOD,
};

pub fn oceanic_next(okshell: OkShell) -> MatugenTheme {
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
