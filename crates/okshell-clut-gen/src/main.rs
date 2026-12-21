use std::fs;
use std::path::PathBuf;

use image::RgbImage;
use lutgen::GenerateLut;
use lutgen::interpolation::GaussianRemapper;
use okshell_config::schema::theme::Themes;
use okshell_matugen::static_theme_mapping::theme_definition;

const HALD_LEVEL: u8 = 8;
const GAUSSIAN_SHAPE: f64 = 96.0;
const GAUSSIAN_NEAREST: usize = 0;
const LUM_FACTOR: f64 = 1.0;
const PRESERVE: bool = false;

/// The theme's full hand-picked palette, as RGB triples.
fn extract_palette(theme_variant: &Themes, name: &str) -> Vec<[u8; 3]> {
    theme_definition(theme_variant)
        .unwrap_or_else(|| panic!("no static palette for {name}"))
        .palette
        .iter()
        .map(|color| parse_hex(color.hex))
        .collect()
}

fn parse_hex(hex: &str) -> [u8; 3] {
    let h = hex.trim_start_matches('#');
    let channel = |i: usize| {
        u8::from_str_radix(&h[i..i + 2], 16).unwrap_or_else(|_| panic!("invalid hex color {hex}"))
    };
    [channel(0), channel(2), channel(4)]
}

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

fn generate_clut(palette: &[[u8; 3]]) -> RgbImage {
    let remapper = GaussianRemapper::new(
        palette,
        GAUSSIAN_SHAPE,
        GAUSSIAN_NEAREST,
        LUM_FACTOR,
        PRESERVE,
    );
    remapper.par_generate_lut(HALD_LEVEL)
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
        let palette = extract_palette(theme_variant, name);
        let clut = generate_clut(&palette);
        let raw = clut.into_raw();

        let path = out_dir.join(format!("{name}.bin"));
        fs::write(&path, &raw).expect("failed to write CLUT file");

        println!(
            "[{}/{}] Generated {} ({} bytes)",
            i + 1,
            total,
            name,
            raw.len()
        );
    }

    println!("\nDone! Generated {total} CLUTs in {}", out_dir.display());
}
