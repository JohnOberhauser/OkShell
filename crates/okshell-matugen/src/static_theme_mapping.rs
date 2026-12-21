use crate::json_struct::{MatugenTheme, OkShell, Palettes};
use crate::static_themes::{
    bauhaus, black_turq, blood_rust, boo, catppuccin_frappe, catppuccin_latte,
    catppuccin_macchiato, catppuccin_mocha, crimson_moonlight, cyberpunk, desert_power, deus,
    dracula, eldritch, ethereal, everforest_dark_hard, everforest_dark_medium,
    everforest_dark_soft, everforest_light_hard, everforest_light_medium, everforest_light_soft,
    forest_stream, gruvbox_dark_hard, gruvbox_dark_medium, gruvbox_dark_soft, gruvbox_light_hard,
    gruvbox_light_medium, gruvbox_light_soft, hackerman, inky_pinky, kanagawa_dragon,
    kanagawa_lotus, kanagawa_wave, lucius_dark, lucius_light, miasma, monokai_classic, nightfox,
    nord_dark, nord_light, oceanic_next, one_dark, osaka_jade, poimandres, radioactive, retro_82,
    rose_pine, rose_pine_dawn, rose_pine_moon, saga, seoul, solarized_dark, solarized_light,
    solitude, space_duck, sunset_cloud, synthwave_84, tokyo_night, tokyo_night_light,
    tokyo_night_storm, varda,
};
use crate::theme_definition::ThemeDefinition;
use crate::theme_roles::{StaticTheme, build_base16, build_colors};
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::theme::{ThemeOverrides, Themes};
use tracing::warn;

/// The colors of a built-in or custom theme, with the user's `overrides` for that
/// theme applied. `None` for themes without fixed colors (default, wallpaper) and
/// custom themes that don't exist.
pub fn static_theme(
    theme: &Themes,
    overrides: &ThemeOverrides,
    okshell: Option<OkShell>,
) -> Option<MatugenTheme> {
    let definition = theme_definition(theme)?.with_overrides(overrides.for_theme(theme));
    let roles = definition.roles();
    Some(MatugenTheme {
        okshell: okshell.unwrap_or_default(),
        image: String::new(),
        is_dark_mode: roles.is_dark_mode,
        mode: if roles.is_dark_mode { "dark" } else { "light" }.to_string(),
        base16: build_base16(&roles, &definition.hues()),
        palettes: Palettes::default(),
        colors: build_colors(&roles),
    })
}

/// Logs overrides of `theme` that name a color its palette doesn't have. Those
/// roles keep their default color.
pub fn warn_unknown_colors(theme: &Themes, overrides: &ThemeOverrides) {
    let (Some(definition), Some(overrides)) = (theme_definition(theme), overrides.for_theme(theme))
    else {
        return;
    };
    for (role, name) in overrides {
        if definition.palette_color(name).is_none() {
            warn!("{theme:?} has no color named {name:?}; using the default for {role:?}");
        }
    }
}

/// A theme's hand-picked colors and full palette. `None` for themes without fixed
/// colors (default, wallpaper) and custom themes that don't exist.
pub fn theme_definition(theme: &Themes) -> Option<ThemeDefinition> {
    match theme {
        Themes::Custom(id) => {
            ThemeDefinition::from_custom(custom_themes().get_untracked().get(id)?)
        }
        built_in => built_in_theme(built_in).map(ThemeDefinition::from),
    }
}

fn built_in_theme(theme: &Themes) -> Option<&'static StaticTheme> {
    Some(match theme {
        Themes::Default | Themes::Wallpaper | Themes::Custom(_) => return None,
        Themes::Bauhaus => &bauhaus::THEME,
        Themes::BlackTurq => &black_turq::THEME,
        Themes::BloodRust => &blood_rust::THEME,
        Themes::Boo => &boo::THEME,
        Themes::CatppuccinFrappe => &catppuccin_frappe::THEME,
        Themes::CatppuccinLatte => &catppuccin_latte::THEME,
        Themes::CatppuccinMacchiato => &catppuccin_macchiato::THEME,
        Themes::CatppuccinMocha => &catppuccin_mocha::THEME,
        Themes::CrimsonMoonlight => &crimson_moonlight::THEME,
        Themes::Cyberpunk => &cyberpunk::THEME,
        Themes::DesertPower => &desert_power::THEME,
        Themes::Deus => &deus::THEME,
        Themes::Dracula => &dracula::THEME,
        Themes::Eldritch => &eldritch::THEME,
        Themes::Ethereal => &ethereal::THEME,
        Themes::EverforestDarkHard => &everforest_dark_hard::THEME,
        Themes::EverforestDarkMedium => &everforest_dark_medium::THEME,
        Themes::EverforestDarkSoft => &everforest_dark_soft::THEME,
        Themes::EverforestLightHard => &everforest_light_hard::THEME,
        Themes::EverforestLightMedium => &everforest_light_medium::THEME,
        Themes::EverforestLightSoft => &everforest_light_soft::THEME,
        Themes::ForestStream => &forest_stream::THEME,
        Themes::GruvboxDarkHard => &gruvbox_dark_hard::THEME,
        Themes::GruvboxDarkMedium => &gruvbox_dark_medium::THEME,
        Themes::GruvboxDarkSoft => &gruvbox_dark_soft::THEME,
        Themes::GruvboxLightHard => &gruvbox_light_hard::THEME,
        Themes::GruvboxLightMedium => &gruvbox_light_medium::THEME,
        Themes::GruvboxLightSoft => &gruvbox_light_soft::THEME,
        Themes::Hackerman => &hackerman::THEME,
        Themes::InkyPinky => &inky_pinky::THEME,
        Themes::KanagawaDragon => &kanagawa_dragon::THEME,
        Themes::KanagawaLotus => &kanagawa_lotus::THEME,
        Themes::KanagawaWave => &kanagawa_wave::THEME,
        Themes::LuciusDark => &lucius_dark::THEME,
        Themes::LuciusLight => &lucius_light::THEME,
        Themes::Miasma => &miasma::THEME,
        Themes::MonokaiClassic => &monokai_classic::THEME,
        Themes::Nightfox => &nightfox::THEME,
        Themes::NordDark => &nord_dark::THEME,
        Themes::NordLight => &nord_light::THEME,
        Themes::OceanicNext => &oceanic_next::THEME,
        Themes::OneDark => &one_dark::THEME,
        Themes::OsakaJade => &osaka_jade::THEME,
        Themes::Poimandres => &poimandres::THEME,
        Themes::Radioactive => &radioactive::THEME,
        Themes::Retro82 => &retro_82::THEME,
        Themes::RosePine => &rose_pine::THEME,
        Themes::RosePineDawn => &rose_pine_dawn::THEME,
        Themes::RosePineMoon => &rose_pine_moon::THEME,
        Themes::Saga => &saga::THEME,
        Themes::Seoul => &seoul::THEME,
        Themes::SolarizedDark => &solarized_dark::THEME,
        Themes::SolarizedLight => &solarized_light::THEME,
        Themes::Solitude => &solitude::THEME,
        Themes::SpaceDuck => &space_duck::THEME,
        Themes::SunsetCloud => &sunset_cloud::THEME,
        Themes::Synthwave84 => &synthwave_84::THEME,
        Themes::TokyoNight => &tokyo_night::THEME,
        Themes::TokyoNightStorm => &tokyo_night_storm::THEME,
        Themes::TokyoNightLight => &tokyo_night_light::THEME,
        Themes::Varda => &varda::THEME,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use okshell_config::schema::theme::ThemeRole;

    const MOCHA: Themes = Themes::CatppuccinMocha;

    fn mocha(overrides: &[(ThemeRole, &str)]) -> MatugenTheme {
        let mut all = ThemeOverrides::default();
        for (role, name) in overrides {
            all.set(MOCHA, *role, Some(name.to_string()));
        }
        static_theme(&MOCHA, &all, None).unwrap()
    }

    #[test]
    fn duplicates_look_the_same_as_the_original() {
        let colors = |definition: &ThemeDefinition| {
            let roles = definition.roles();
            let base16 = build_base16(&roles, &definition.hues());
            (
                roles.is_dark_mode,
                serde_json::to_string(&build_colors(&roles)).unwrap(),
                serde_json::to_string(&base16).unwrap(),
            )
        };
        for theme in Themes::built_in() {
            let Some(original) = theme_definition(theme) else {
                continue;
            };
            // `from_custom` also fails if a color isn't in the palette.
            let copy = ThemeDefinition::from_custom(&original.to_custom("Copy".to_string()))
                .unwrap_or_else(|| panic!("{theme:?} uses a color outside its palette"));
            assert_eq!(colors(&copy), colors(&original), "{theme:?}");
        }
    }

    #[test]
    fn override_changes_the_role_and_what_derives_from_it() {
        let default = mocha(&[]);
        let custom = mocha(&[(ThemeRole::Primary, "SKY")]);

        assert_eq!(custom.colors.primary.default.color, "#89DCEB");
        assert_ne!(
            custom.colors.primary_container.default.color,
            default.colors.primary_container.default.color
        );
        assert_eq!(
            custom.colors.secondary.default.color,
            default.colors.secondary.default.color
        );
    }

    #[test]
    fn override_only_affects_its_own_theme() {
        let mut overrides = ThemeOverrides::default();
        overrides.set(MOCHA.clone(), ThemeRole::Primary, Some("SKY".to_string()));
        let primary = |overrides: &ThemeOverrides| {
            static_theme(&Themes::CatppuccinLatte, overrides, None)
                .unwrap()
                .colors
                .primary
                .default
                .color
        };
        assert_eq!(primary(&overrides), primary(&ThemeOverrides::default()));
    }

    #[test]
    fn color_names_ignore_case_and_unknown_ones_fall_back() {
        let primary = |name| {
            mocha(&[(ThemeRole::Primary, name)])
                .colors
                .primary
                .default
                .color
        };
        assert_eq!(primary("sky"), "#89DCEB");
        assert_eq!(primary("NOPE"), "#B4BEFE");
    }

    #[test]
    fn swapping_surface_and_text_switches_to_light_mode() {
        assert!(mocha(&[(ThemeRole::Surface, "MANTLE")]).is_dark_mode);
        let swapped = mocha(&[(ThemeRole::Surface, "TEXT"), (ThemeRole::OnSurface, "BASE")]);
        assert!(!swapped.is_dark_mode);
        assert_eq!(swapped.mode, "light");
    }
}
