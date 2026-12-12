use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    CRYPT = "#111113",
    VAULT = "#1A1A1F",
    WRAITH = "#E4DCEC",
    GRAVE = "#222827",
    LILAC = "#D5A8E4",
    SPIRIT = "#9C75DD",
    NIGHTSHADE = "#654A96",
    BONE = "#E6EBE5",
    FOG = "#5D6F74",
    CURSE = "#CD749C",
    WISP = "#63B0B0",
    MOONBEAM = "#C0C0DD",
    GLOAM = "#5786BC",
    SHROUD = "#3F3442",
    MIST = "#849DA2",
    PARCHMENT = "#D9D6CF",
    FROST = "#A9D1DF",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: CRYPT,
    on_surface: WRAITH,
    on_surface_variant: MIST,
    primary: SPIRIT,
    secondary: WISP,
    tertiary: GLOAM,
    error: CURSE,
    outline: FOG,
    outline_variant: GRAVE,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: CURSE,
    orange: LILAC,
    yellow: MOONBEAM,
    green: SPIRIT,
    cyan: WISP,
    blue: GLOAM,
    purple: NIGHTSHADE,
    brown: SHROUD,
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
