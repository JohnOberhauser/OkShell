use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::theme_roles::{Base16Hues, ThemeRoles, build_base16, build_colors, theme_palette};

theme_palette! {
    LOTUS_INK1 = "#545464",
    LOTUS_INK2 = "#43436C",
    LOTUS_GRAY = "#DCD7BA",
    LOTUS_GRAY2 = "#716E61",
    LOTUS_GRAY3 = "#8A8980",
    LOTUS_WHITE0 = "#D5CEA3",
    LOTUS_WHITE1 = "#DCD5AC",
    LOTUS_WHITE2 = "#E5DDB0",
    LOTUS_WHITE3 = "#F2ECBC",
    LOTUS_WHITE4 = "#E7DBA0",
    LOTUS_WHITE5 = "#E4D794",
    LOTUS_VIOLET1 = "#A09CAC",
    LOTUS_VIOLET2 = "#766B90",
    LOTUS_VIOLET3 = "#C9CBD1",
    LOTUS_VIOLET4 = "#624C83",
    LOTUS_BLUE1 = "#C7D7E0",
    LOTUS_BLUE2 = "#B5CBD2",
    LOTUS_BLUE3 = "#9FB5C9",
    LOTUS_BLUE4 = "#4D699B",
    LOTUS_BLUE5 = "#5D57A3",
    LOTUS_GREEN = "#6F894E",
    LOTUS_GREEN2 = "#6E915F",
    LOTUS_GREEN3 = "#B7D0AE",
    LOTUS_PINK = "#B35B79",
    LOTUS_ORANGE = "#CC6D00",
    LOTUS_ORANGE2 = "#E98A00",
    LOTUS_YELLOW = "#77713F",
    LOTUS_YELLOW2 = "#836F4A",
    LOTUS_YELLOW3 = "#DE9800",
    LOTUS_YELLOW4 = "#F9D791",
    LOTUS_RED = "#C84053",
    LOTUS_RED2 = "#D7474B",
    LOTUS_RED3 = "#E82424",
    LOTUS_RED4 = "#D9A594",
    LOTUS_AQUA = "#597B75",
    LOTUS_AQUA2 = "#5E857A",
    LOTUS_TEAL1 = "#4E8CA2",
    LOTUS_TEAL2 = "#6693BF",
    LOTUS_TEAL3 = "#5A7785",
    LOTUS_CYAN = "#D7E3D8",
}

const ROLES: ThemeRoles = ThemeRoles {
    is_dark_mode: false,
    surface: LOTUS_WHITE3,
    on_surface: LOTUS_INK1,
    on_surface_variant: LOTUS_INK2,
    primary: LOTUS_BLUE4,
    secondary: LOTUS_VIOLET4,
    tertiary: LOTUS_AQUA,
    error: LOTUS_RED3,
    outline: LOTUS_GRAY2,
    outline_variant: LOTUS_VIOLET1,
    container_tint: None,
};

const HUES: Base16Hues = Base16Hues {
    red: LOTUS_RED,
    orange: LOTUS_ORANGE,
    yellow: LOTUS_YELLOW,
    green: LOTUS_GREEN,
    cyan: LOTUS_AQUA,
    blue: LOTUS_BLUE4,
    purple: LOTUS_VIOLET4,
    brown: LOTUS_PINK,
};

pub fn kanagawa_lotus(okshell: OkShell) -> MatugenTheme {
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
