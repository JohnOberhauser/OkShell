use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    NIGHTFALL = "#0E0F06",
    GLOAMING = "#1A1C0D",
    BRACKEN = "#262904",
    EARTH = "#3C2E1A",
    HAZE = "#5D6F74",
    SAGE = "#809D7B",
    OLIVE = "#8D9A59",
    STRAW = "#BBC373",
    GOLD = "#DAD36D",
    CHARTREUSE = "#E0EC7A",
    SUNLIGHT = "#FFFFCF",
    MEADOW = "#71D17C",
    DUSK = "#40719C",
    LAVENDER = "#947FBC",
    FLAMINGO = "#CD6D91",
    EMBER = "#BC5050",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHTFALL,
    on_surface: SUNLIGHT,
    on_surface_variant: SAGE,
    primary: STRAW,
    secondary: FLAMINGO,
    tertiary: MEADOW,
    error: EMBER,
    outline: HAZE,
    outline_variant: BRACKEN,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: EMBER,
    orange: FLAMINGO,
    yellow: STRAW,
    green: OLIVE,
    cyan: MEADOW,
    blue: DUSK,
    purple: LAVENDER,
    brown: EARTH,
};

pub fn sunset_cloud(okshell: OkShell) -> MatugenTheme {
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
