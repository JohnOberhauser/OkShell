use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    NIGHT = "#0B0C0B",
    THICKET = "#101C14",
    MIST = "#E3F5E7",
    CANOPY = "#0D1F0F",
    LILAC = "#CAADE1",
    IRIS = "#7A77CD",
    STREAM = "#89D9D0",
    DEW = "#E8F4E7",
    FERN = "#3C7153",
    BERRY = "#C7566F",
    JADE = "#41B193",
    SLATE = "#A5C1CD",
    RIVER = "#3788A2",
    MOSS = "#243528",
    SAGE = "#609F83",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: NIGHT,
    on_surface: MIST,
    on_surface_variant: SAGE,
    primary: JADE,
    secondary: RIVER,
    tertiary: IRIS,
    error: BERRY,
    outline: FERN,
    outline_variant: CANOPY,
    container_tint: Some(MOSS),
};

const HUES: Base16Hues = Base16Hues {
    red: BERRY,
    orange: SLATE,
    yellow: LILAC,
    green: JADE,
    cyan: STREAM,
    blue: RIVER,
    purple: IRIS,
    brown: MOSS,
};

pub fn forest_stream(okshell: OkShell) -> MatugenTheme {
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
