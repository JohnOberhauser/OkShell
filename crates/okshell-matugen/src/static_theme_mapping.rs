use crate::json_struct::{MatugenTheme, OkShell};
use crate::static_themes::bauhaus::bauhaus;
use crate::static_themes::black_turq::black_turq;
use crate::static_themes::bloodrust::blood_rust;
use crate::static_themes::boo::boo;
use crate::static_themes::catppuccin_frappe::catppuccin_frappe;
use crate::static_themes::catppuccin_latte::catppuccin_latte;
use crate::static_themes::catppuccin_macchiato::catppuccin_macchiato;
use crate::static_themes::catppuccin_mocha::catppuccin_mocha;
use crate::static_themes::crimson_moonlight::crimson_moonlight;
use crate::static_themes::cyberpunk::cyberpunk;
use crate::static_themes::desert_power::desert_power;
use crate::static_themes::deus::deus;
use crate::static_themes::dracula::dracula;
use crate::static_themes::eldritch::eldritch;
use crate::static_themes::ethereal::ethereal;
use crate::static_themes::everforest_dark_hard::everforest_dark_hard;
use crate::static_themes::everforest_dark_medium::everforest_dark_medium;
use crate::static_themes::everforest_dark_soft::everforest_dark_soft;
use crate::static_themes::everforest_light_hard::everforest_light_hard;
use crate::static_themes::everforest_light_medium::everforest_light_medium;
use crate::static_themes::everforest_light_soft::everforest_light_soft;
use crate::static_themes::forest_stream::forest_stream;
use crate::static_themes::gruvbox_dark_hard::gruvbox_dark_hard;
use crate::static_themes::gruvbox_dark_medium::gruvbox_dark_medium;
use crate::static_themes::gruvbox_dark_soft::gruvbox_dark_soft;
use crate::static_themes::gruvbox_light_hard::gruvbox_light_hard;
use crate::static_themes::gruvbox_light_medium::gruvbox_light_medium;
use crate::static_themes::gruvbox_light_soft::gruvbox_light_soft;
use crate::static_themes::hackerman::hackerman;
use crate::static_themes::inky_pinky::inky_pinky;
use crate::static_themes::kanagawa_dragon::kanagawa_dragon;
use crate::static_themes::kanagawa_lotus::kanagawa_lotus;
use crate::static_themes::kanagawa_wave::kanagawa_wave;
use crate::static_themes::lucius_dark::lucius_dark;
use crate::static_themes::lucius_light::lucius_light;
use crate::static_themes::miasma::miasma;
use crate::static_themes::monokai_classic::monokai_classic;
use crate::static_themes::nightfox::nightfox;
use crate::static_themes::nord_dark::nord_dark;
use crate::static_themes::nord_light::nord_light;
use crate::static_themes::oceanic_next::oceanic_next;
use crate::static_themes::one_dark::one_dark;
use crate::static_themes::osaka_jade::osaka_jade;
use crate::static_themes::poimandres::poimandres;
use crate::static_themes::radioactive::radioactive;
use crate::static_themes::retro_82::retro_82;
use crate::static_themes::rose_pine::rose_pine;
use crate::static_themes::rose_pine_dawn::rose_pine_dawn;
use crate::static_themes::rose_pine_moon::rose_pine_moon;
use crate::static_themes::saga::saga;
use crate::static_themes::seoul::seoul;
use crate::static_themes::solarized_dark::solarized_dark;
use crate::static_themes::solarized_light::solarized_light;
use crate::static_themes::solitude::solitude;
use crate::static_themes::space_duck::space_duck;
use crate::static_themes::sunset_cloud::sunset_cloud;
use crate::static_themes::synthwave_84::synthwave84;
use crate::static_themes::tokyo_night::tokyo_night;
use crate::static_themes::tokyo_night_light::tokyo_night_light;
use crate::static_themes::tokyo_night_storm::tokyo_night_storm;
use crate::static_themes::varda::varda;
use okshell_config::schema::themes::Themes;

pub fn static_theme(theme: &Themes, okshell: Option<OkShell>) -> Option<MatugenTheme> {
    let okshell = okshell.unwrap_or_default();
    match theme {
        Themes::Default | Themes::Wallpaper => None,
        Themes::Bauhaus => Some(bauhaus(okshell)),
        Themes::BlackTurq => Some(black_turq(okshell)),
        Themes::BloodRust => Some(blood_rust(okshell)),
        Themes::Boo => Some(boo(okshell)),
        Themes::CatppuccinFrappe => Some(catppuccin_frappe(okshell)),
        Themes::CatppuccinLatte => Some(catppuccin_latte(okshell)),
        Themes::CatppuccinMacchiato => Some(catppuccin_macchiato(okshell)),
        Themes::CatppuccinMocha => Some(catppuccin_mocha(okshell)),
        Themes::CrimsonMoonlight => Some(crimson_moonlight(okshell)),
        Themes::Cyberpunk => Some(cyberpunk(okshell)),
        Themes::DesertPower => Some(desert_power(okshell)),
        Themes::Deus => Some(deus(okshell)),
        Themes::Dracula => Some(dracula(okshell)),
        Themes::Eldritch => Some(eldritch(okshell)),
        Themes::Ethereal => Some(ethereal(okshell)),
        Themes::EverforestDarkHard => Some(everforest_dark_hard(okshell)),
        Themes::EverforestDarkMedium => Some(everforest_dark_medium(okshell)),
        Themes::EverforestDarkSoft => Some(everforest_dark_soft(okshell)),
        Themes::EverforestLightHard => Some(everforest_light_hard(okshell)),
        Themes::EverforestLightMedium => Some(everforest_light_medium(okshell)),
        Themes::EverforestLightSoft => Some(everforest_light_soft(okshell)),
        Themes::ForestStream => Some(forest_stream(okshell)),
        Themes::GruvboxDarkHard => Some(gruvbox_dark_hard(okshell)),
        Themes::GruvboxDarkMedium => Some(gruvbox_dark_medium(okshell)),
        Themes::GruvboxDarkSoft => Some(gruvbox_dark_soft(okshell)),
        Themes::GruvboxLightHard => Some(gruvbox_light_hard(okshell)),
        Themes::GruvboxLightMedium => Some(gruvbox_light_medium(okshell)),
        Themes::GruvboxLightSoft => Some(gruvbox_light_soft(okshell)),
        Themes::Hackerman => Some(hackerman(okshell)),
        Themes::InkyPinky => Some(inky_pinky(okshell)),
        Themes::KanagawaDragon => Some(kanagawa_dragon(okshell)),
        Themes::KanagawaLotus => Some(kanagawa_lotus(okshell)),
        Themes::KanagawaWave => Some(kanagawa_wave(okshell)),
        Themes::LuciusDark => Some(lucius_dark(okshell)),
        Themes::LuciusLight => Some(lucius_light(okshell)),
        Themes::Miasma => Some(miasma(okshell)),
        Themes::MonokaiClassic => Some(monokai_classic(okshell)),
        Themes::Nightfox => Some(nightfox(okshell)),
        Themes::NordDark => Some(nord_dark(okshell)),
        Themes::NordLight => Some(nord_light(okshell)),
        Themes::OceanicNext => Some(oceanic_next(okshell)),
        Themes::OneDark => Some(one_dark(okshell)),
        Themes::OsakaJade => Some(osaka_jade(okshell)),
        Themes::Poimandres => Some(poimandres(okshell)),
        Themes::Radioactive => Some(radioactive(okshell)),
        Themes::Retro82 => Some(retro_82(okshell)),
        Themes::RosePine => Some(rose_pine(okshell)),
        Themes::RosePineDawn => Some(rose_pine_dawn(okshell)),
        Themes::RosePineMoon => Some(rose_pine_moon(okshell)),
        Themes::Saga => Some(saga(okshell)),
        Themes::Seoul => Some(seoul(okshell)),
        Themes::SolarizedDark => Some(solarized_dark(okshell)),
        Themes::SolarizedLight => Some(solarized_light(okshell)),
        Themes::Solitude => Some(solitude(okshell)),
        Themes::SpaceDuck => Some(space_duck(okshell)),
        Themes::SunsetCloud => Some(sunset_cloud(okshell)),
        Themes::Synthwave84 => Some(synthwave84(okshell)),
        Themes::TokyoNight => Some(tokyo_night(okshell)),
        Themes::TokyoNightStorm => Some(tokyo_night_storm(okshell)),
        Themes::TokyoNightLight => Some(tokyo_night_light(okshell)),
        Themes::Varda => Some(varda(okshell)),
    }
}
