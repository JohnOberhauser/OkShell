use std::fs;
use std::path::PathBuf;

use okshell_clut_gen::{generate_clut, palette_rgb};
use okshell_config::schema::theme::Themes;
use okshell_matugen::static_theme_mapping::theme_definition;

fn static_themes() -> Vec<(&'static str, Themes)> {
    vec![
        ("bauhaus", Themes::Bauhaus),
        ("black_turq", Themes::BlackTurq),
        ("blood_rust", Themes::BloodRust),
        ("boo", Themes::Boo),
        ("catppuccin_frappe", Themes::CatppuccinFrappe),
        ("catppuccin_latte", Themes::CatppuccinLatte),
        ("catppuccin_macchiato", Themes::CatppuccinMacchiato),
        ("catppuccin_mocha", Themes::CatppuccinMocha),
        ("crimson_moonlight", Themes::CrimsonMoonlight),
        ("cyberpunk", Themes::Cyberpunk),
        ("desert_power", Themes::DesertPower),
        ("deus", Themes::Deus),
        ("dracula", Themes::Dracula),
        ("eldritch", Themes::Eldritch),
        ("ethereal", Themes::Ethereal),
        ("everforest_dark_hard", Themes::EverforestDarkHard),
        ("everforest_dark_medium", Themes::EverforestDarkMedium),
        ("everforest_dark_soft", Themes::EverforestDarkSoft),
        ("everforest_light_hard", Themes::EverforestLightHard),
        ("everforest_light_medium", Themes::EverforestLightMedium),
        ("everforest_light_soft", Themes::EverforestLightSoft),
        ("forest_stream", Themes::ForestStream),
        ("gruvbox_dark_hard", Themes::GruvboxDarkHard),
        ("gruvbox_dark_medium", Themes::GruvboxDarkMedium),
        ("gruvbox_dark_soft", Themes::GruvboxDarkSoft),
        ("gruvbox_light_hard", Themes::GruvboxLightHard),
        ("gruvbox_light_medium", Themes::GruvboxLightMedium),
        ("gruvbox_light_soft", Themes::GruvboxLightSoft),
        ("hackerman", Themes::Hackerman),
        ("inky_pinky", Themes::InkyPinky),
        ("kanagawa_dragon", Themes::KanagawaDragon),
        ("kanagawa_lotus", Themes::KanagawaLotus),
        ("kanagawa_wave", Themes::KanagawaWave),
        ("lucius_dark", Themes::LuciusDark),
        ("lucius_light", Themes::LuciusLight),
        ("miasma", Themes::Miasma),
        ("monokai_classic", Themes::MonokaiClassic),
        ("nightfox", Themes::Nightfox),
        ("nord_dark", Themes::NordDark),
        ("nord_light", Themes::NordLight),
        ("oceanic_next", Themes::OceanicNext),
        ("one_dark", Themes::OneDark),
        ("osaka_jade", Themes::OsakaJade),
        ("poimandres", Themes::Poimandres),
        ("radioactive", Themes::Radioactive),
        ("retro_82", Themes::Retro82),
        ("rose_pine", Themes::RosePine),
        ("rose_pine_dawn", Themes::RosePineDawn),
        ("rose_pine_moon", Themes::RosePineMoon),
        ("saga", Themes::Saga),
        ("seoul", Themes::Seoul),
        ("solarized_dark", Themes::SolarizedDark),
        ("solarized_light", Themes::SolarizedLight),
        ("solitude", Themes::Solitude),
        ("space_duck", Themes::SpaceDuck),
        ("sunset_cloud", Themes::SunsetCloud),
        ("synthwave_84", Themes::Synthwave84),
        ("tokyo_night", Themes::TokyoNight),
        ("tokyo_night_storm", Themes::TokyoNightStorm),
        ("tokyo_night_light", Themes::TokyoNightLight),
        ("varda", Themes::Varda),
    ]
}

fn main() {
    let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("okshell_clut_gen must be in a workspace")
        .join("okshell-image")
        .join("cluts");

    fs::create_dir_all(&out_dir).expect("failed to create cluts directory");

    let themes = static_themes();
    let total = themes.len();

    for (i, (name, theme_variant)) in themes.iter().enumerate() {
        let definition = theme_definition(theme_variant)
            .unwrap_or_else(|| panic!("no static palette for {name}"));
        let clut = generate_clut(&palette_rgb(&definition));

        let path = out_dir.join(format!("{name}.bin"));
        fs::write(&path, &clut).expect("failed to write CLUT file");

        println!(
            "[{}/{}] Generated {} ({} bytes)",
            i + 1,
            total,
            name,
            clut.len()
        );
    }

    println!("\nDone! Generated {total} CLUTs in {}", out_dir.display());
}
