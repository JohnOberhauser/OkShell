use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    SUMI_INK0 = "#16161D",
    SUMI_INK1 = "#181820",
    SUMI_INK2 = "#1A1A22",
    SUMI_INK3 = "#1F1F28",
    SUMI_INK4 = "#2A2A37",
    SUMI_INK5 = "#363646",
    SUMI_INK6 = "#54546D",
    WAVE_BLUE1 = "#223249",
    WAVE_BLUE2 = "#2D4F67",
    WINTER_GREEN = "#2B3328",
    WINTER_YELLOW = "#49443C",
    WINTER_RED = "#43242B",
    WINTER_BLUE = "#252535",
    AUTUMN_GREEN = "#76946A",
    AUTUMN_RED = "#C34043",
    AUTUMN_YELLOW = "#DCA561",
    SAMURAI_RED = "#E82424",
    RONIN_YELLOW = "#FF9E3B",
    WAVE_AQUA1 = "#6A9589",
    DRAGON_BLUE = "#658594",
    OLD_WHITE = "#C8C093",
    FUJI_WHITE = "#DCD7BA",
    FUJI_GRAY = "#727169",
    ONI_VIOLET = "#957FB8",
    ONI_VIOLET2 = "#B8B4D0",
    CRYSTAL_BLUE = "#7E9CD8",
    SPRING_VIOLET1 = "#938AA9",
    SPRING_VIOLET2 = "#9CABCA",
    SPRING_BLUE = "#7FB4CA",
    LIGHT_BLUE = "#A3D4D5",
    WAVE_AQUA2 = "#7AA89F",
    SPRING_GREEN = "#98BB6C",
    BOAT_YELLOW1 = "#938056",
    BOAT_YELLOW2 = "#C0A36E",
    CARP_YELLOW = "#E6C384",
    SAKURA_PINK = "#D27E99",
    WAVE_RED = "#E46876",
    PEACH_RED = "#FF5D62",
    SURIMI_ORANGE = "#FFA066",
    KATANA_GRAY = "#717C7C",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: true,
    surface: SUMI_INK3,
    on_surface: FUJI_WHITE,
    on_surface_variant: OLD_WHITE,
    primary: CRYSTAL_BLUE,
    secondary: ONI_VIOLET,
    tertiary: WAVE_AQUA2,
    error: SAMURAI_RED,
    outline: SPRING_VIOLET1,
    outline_variant: SUMI_INK6,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: AUTUMN_RED,
    orange: SURIMI_ORANGE,
    yellow: CARP_YELLOW,
    green: SPRING_GREEN,
    cyan: WAVE_AQUA2,
    blue: CRYSTAL_BLUE,
    purple: ONI_VIOLET,
    brown: SAKURA_PINK,
};

pub fn kanagawa_wave(okshell: OkShell) -> MatugenTheme {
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
