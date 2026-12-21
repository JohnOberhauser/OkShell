//! Generates the Hald CLUTs that recolor images to a theme's palette. The binary
//! precomputes them for the built-in themes; custom themes get theirs at runtime.

use lutgen::GenerateLut;
use lutgen::interpolation::GaussianRemapper;
use okshell_matugen::theme_definition::ThemeDefinition;

const HALD_LEVEL: u8 = 8;
const GAUSSIAN_SHAPE: f64 = 96.0;
const GAUSSIAN_NEAREST: usize = 0;
const LUM_FACTOR: f64 = 1.0;
const PRESERVE: bool = false;

/// The theme's full palette, as RGB triples.
pub fn palette_rgb(theme: &ThemeDefinition) -> Vec<[u8; 3]> {
    theme
        .palette
        .iter()
        .map(|color| parse_hex(&color.hex))
        .collect()
}

fn parse_hex(hex: &str) -> [u8; 3] {
    let h = hex.trim_start_matches('#');
    let channel = |i: usize| {
        u8::from_str_radix(&h[i..i + 2], 16).unwrap_or_else(|_| panic!("invalid hex color {hex}"))
    };
    [channel(0), channel(2), channel(4)]
}

/// The pixels of a level-8 Hald CLUT (512x512 RGB).
pub fn generate_clut(palette: &[[u8; 3]]) -> Vec<u8> {
    let remapper = GaussianRemapper::new(
        palette,
        GAUSSIAN_SHAPE,
        GAUSSIAN_NEAREST,
        LUM_FACTOR,
        PRESERVE,
    );
    remapper.par_generate_lut(HALD_LEVEL).into_raw()
}
