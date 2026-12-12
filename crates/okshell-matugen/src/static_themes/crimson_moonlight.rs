use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    OBSIDIAN = "#0F0E0E",
    CINDER = "#1A1414",
    MOONLIGHT = "#F9F2F3",
    SOOT = "#201C1C",
    BLUSH = "#FCA2AE",
    CRIMSON = "#E15774",
    DUSTY_ROSE = "#BC969A",
    PLUM = "#714E75",
    PETAL = "#E9BFC4",
    PEARL = "#F9F1F2",
    ASH = "#796769",
    SCARLET = "#DD5571",
    ROSE = "#D19299",
    GARNET = "#B96A76",
    OXBLOOD = "#473234",
    SMOKE = "#AB9295",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: OBSIDIAN,
    on_surface: MOONLIGHT,
    on_surface_variant: SMOKE,
    primary: CRIMSON,
    secondary: BLUSH,
    tertiary: PLUM,
    error: SCARLET,
    outline: ASH,
    outline_variant: SOOT,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: SCARLET,
    orange: CRIMSON,
    yellow: BLUSH,
    green: DUSTY_ROSE,
    cyan: ROSE,
    blue: GARNET,
    purple: PLUM,
    brown: OXBLOOD,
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
