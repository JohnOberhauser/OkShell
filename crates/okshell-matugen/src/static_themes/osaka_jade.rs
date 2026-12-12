use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    JADE_NIGHT = "#111C18",
    MOSS_SHADE = "#192722",
    PINE = "#23372B",
    CEDAR = "#2E453A",
    LICHEN = "#53685B",
    CELADON = "#75BBB3",
    SEAGLASS = "#ACD4CF",
    RICE_PAPER = "#C1C497",
    PEARL = "#F6F5DD",
    MATCHA = "#509475",
    BAMBOO = "#549E6A",
    JADE = "#2DD5B7",
    VERMILION = "#FF5345",
    GOLD = "#E5C736",
    SAND = "#D7C995",
    SAKURA = "#D2689C",
    PEACH_BLOSSOM = "#DB9F9C",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: JADE_NIGHT,
    on_surface: RICE_PAPER,
    on_surface_variant: SEAGLASS,
    primary: MATCHA,
    secondary: JADE,
    tertiary: SAKURA,
    error: VERMILION,
    outline: LICHEN,
    outline_variant: CEDAR,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: VERMILION,
    orange: GOLD,
    yellow: SAND,
    green: BAMBOO,
    cyan: JADE,
    blue: MATCHA,
    purple: SAKURA,
    brown: PEACH_BLOSSOM,
};

pub fn osaka_jade(okshell: OkShell) -> MatugenTheme {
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
