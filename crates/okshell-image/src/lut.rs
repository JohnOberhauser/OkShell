use std::borrow::Cow;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use image::{ImageBuffer, Rgb, RgbaImage};
use lutgen::identity::correct_image;
use okshell_clut_gen::{generate_clut, palette_rgb};
use okshell_config::schema::theme::Themes;
use okshell_matugen::static_theme_mapping::theme_definition;
use relm4::gtk;
use relm4::gtk::gdk_pixbuf::Pixbuf;
use relm4::gtk::prelude::{Cast, GskRendererExt, SnapshotExt, TextureExt, TextureExtManual};

const CLUT_BAUHAUS: &[u8] = include_bytes!("../cluts/bauhaus.bin");
const CLUT_BLACK_TURQ: &[u8] = include_bytes!("../cluts/black_turq.bin");
const CLUT_BLOOD_RUST: &[u8] = include_bytes!("../cluts/blood_rust.bin");
const CLUT_BOO: &[u8] = include_bytes!("../cluts/boo.bin");
const CLUT_CATPPUCCIN_FRAPPE: &[u8] = include_bytes!("../cluts/catppuccin_frappe.bin");
const CLUT_CATPPUCCIN_LATTE: &[u8] = include_bytes!("../cluts/catppuccin_latte.bin");
const CLUT_CATPPUCCIN_MACCHIATO: &[u8] = include_bytes!("../cluts/catppuccin_macchiato.bin");
const CLUT_CATPPUCCIN_MOCHA: &[u8] = include_bytes!("../cluts/catppuccin_mocha.bin");
const CLUT_CRIMSON_MOONLIGHT: &[u8] = include_bytes!("../cluts/crimson_moonlight.bin");
const CLUT_CYBERPUNK: &[u8] = include_bytes!("../cluts/cyberpunk.bin");
const CLUT_DESERT_POWER: &[u8] = include_bytes!("../cluts/desert_power.bin");
const CLUT_DEUS: &[u8] = include_bytes!("../cluts/deus.bin");
const CLUT_DRACULA: &[u8] = include_bytes!("../cluts/dracula.bin");
const CLUT_ELDRITCH: &[u8] = include_bytes!("../cluts/eldritch.bin");
const CLUT_ETHEREAL: &[u8] = include_bytes!("../cluts/ethereal.bin");
const CLUT_EVERFOREST_DARK_HARD: &[u8] = include_bytes!("../cluts/everforest_dark_hard.bin");
const CLUT_EVERFOREST_DARK_MEDIUM: &[u8] = include_bytes!("../cluts/everforest_dark_medium.bin");
const CLUT_EVERFOREST_DARK_SOFT: &[u8] = include_bytes!("../cluts/everforest_dark_soft.bin");
const CLUT_EVERFOREST_LIGHT_HARD: &[u8] = include_bytes!("../cluts/everforest_light_hard.bin");
const CLUT_EVERFOREST_LIGHT_MEDIUM: &[u8] = include_bytes!("../cluts/everforest_light_medium.bin");
const CLUT_EVERFOREST_LIGHT_SOFT: &[u8] = include_bytes!("../cluts/everforest_light_soft.bin");
const CLUT_FOREST_STREAM: &[u8] = include_bytes!("../cluts/forest_stream.bin");
const CLUT_GRUVBOX_DARK_HARD: &[u8] = include_bytes!("../cluts/gruvbox_dark_hard.bin");
const CLUT_GRUVBOX_DARK_MEDIUM: &[u8] = include_bytes!("../cluts/gruvbox_dark_medium.bin");
const CLUT_GRUVBOX_DARK_SOFT: &[u8] = include_bytes!("../cluts/gruvbox_dark_soft.bin");
const CLUT_GRUVBOX_LIGHT_HARD: &[u8] = include_bytes!("../cluts/gruvbox_light_hard.bin");
const CLUT_GRUVBOX_LIGHT_MEDIUM: &[u8] = include_bytes!("../cluts/gruvbox_light_medium.bin");
const CLUT_GRUVBOX_LIGHT_SOFT: &[u8] = include_bytes!("../cluts/gruvbox_light_soft.bin");
const CLUT_HACKERMAN: &[u8] = include_bytes!("../cluts/hackerman.bin");
const CLUT_INKY_PINKY: &[u8] = include_bytes!("../cluts/inky_pinky.bin");
const CLUT_KANAGAWA_DRAGON: &[u8] = include_bytes!("../cluts/kanagawa_dragon.bin");
const CLUT_KANAGAWA_LOTUS: &[u8] = include_bytes!("../cluts/kanagawa_lotus.bin");
const CLUT_KANAGAWA_WAVE: &[u8] = include_bytes!("../cluts/kanagawa_wave.bin");
const CLUT_LUCIUS_DARK: &[u8] = include_bytes!("../cluts/lucius_dark.bin");
const CLUT_LUCIUS_LIGHT: &[u8] = include_bytes!("../cluts/lucius_light.bin");
const CLUT_MIASMA: &[u8] = include_bytes!("../cluts/miasma.bin");
const CLUT_MONOKAI_CLASSIC: &[u8] = include_bytes!("../cluts/monokai_classic.bin");
const CLUT_NIGHTFOX: &[u8] = include_bytes!("../cluts/nightfox.bin");
const CLUT_NORD_DARK: &[u8] = include_bytes!("../cluts/nord_dark.bin");
const CLUT_NORD_LIGHT: &[u8] = include_bytes!("../cluts/nord_light.bin");
const CLUT_OCEANIC_NEXT: &[u8] = include_bytes!("../cluts/oceanic_next.bin");
const CLUT_ONE_DARK: &[u8] = include_bytes!("../cluts/one_dark.bin");
const CLUT_OSAKA_JADE: &[u8] = include_bytes!("../cluts/osaka_jade.bin");
const CLUT_POIMANDRES: &[u8] = include_bytes!("../cluts/poimandres.bin");
const CLUT_RADIOACTIVE: &[u8] = include_bytes!("../cluts/radioactive.bin");
const CLUT_RETRO_82: &[u8] = include_bytes!("../cluts/retro_82.bin");
const CLUT_ROSE_PINE: &[u8] = include_bytes!("../cluts/rose_pine.bin");
const CLUT_ROSE_PINE_DAWN: &[u8] = include_bytes!("../cluts/rose_pine_dawn.bin");
const CLUT_ROSE_PINE_MOON: &[u8] = include_bytes!("../cluts/rose_pine_moon.bin");
const CLUT_SAGA: &[u8] = include_bytes!("../cluts/saga.bin");
const CLUT_SEOUL: &[u8] = include_bytes!("../cluts/seoul.bin");
const CLUT_SOLARIZED_DARK: &[u8] = include_bytes!("../cluts/solarized_dark.bin");
const CLUT_SOLARIZED_LIGHT: &[u8] = include_bytes!("../cluts/solarized_light.bin");
const CLUT_SOLITUDE: &[u8] = include_bytes!("../cluts/solitude.bin");
const CLUT_SPACE_DUCK: &[u8] = include_bytes!("../cluts/space_duck.bin");
const CLUT_SUNSET_CLOUD: &[u8] = include_bytes!("../cluts/sunset_cloud.bin");
const CLUT_SYNTHWAVE_84: &[u8] = include_bytes!("../cluts/synthwave_84.bin");
const CLUT_TOKYO_NIGHT: &[u8] = include_bytes!("../cluts/tokyo_night.bin");
const CLUT_TOKYO_NIGHT_STORM: &[u8] = include_bytes!("../cluts/tokyo_night_storm.bin");
const CLUT_TOKYO_NIGHT_LIGHT: &[u8] = include_bytes!("../cluts/tokyo_night_light.bin");
const CLUT_VARDA: &[u8] = include_bytes!("../cluts/varda.bin");

/// Whether images can be recolored to `theme`. False for `Default` and `Wallpaper`
/// (dynamic themes) and custom themes that don't exist.
pub fn has_clut(theme: &Themes) -> bool {
    match theme {
        Themes::Custom(_) => theme_definition(theme).is_some(),
        built_in => embedded_clut(built_in).is_some(),
    }
}

/// The Hald CLUT for `theme`: precomputed for built-in themes, generated for custom
/// ones.
fn theme_clut(theme: &Themes) -> Option<Cow<'static, [u8]>> {
    match theme {
        Themes::Custom(_) => {
            let palette = palette_rgb(&theme_definition(theme)?);
            Some(Cow::Owned(cached_clut(palette)))
        }
        built_in => embedded_clut(built_in).map(Cow::Borrowed),
    }
}

/// The Hald CLUT for `theme` as RGB pixels, [`HALD8_DIM`] on each side, with
/// `strength` already applied: at 0.0 it leaves colors as they are.
///
/// Returns `None` if the theme has no CLUT (see [`has_clut`]).
pub fn theme_hald_clut(theme: &Themes, strength: f64) -> Option<Vec<u8>> {
    let mut clut = theme_clut(theme)?.into_owned();
    if strength < 1.0 {
        blend_buffers(&mut clut, &identity_clut(), strength);
    }
    Some(clut)
}

/// The Hald CLUT that changes nothing. Red varies fastest, then green, then blue.
fn identity_clut() -> Vec<u8> {
    let steps = u32::from(HALD_LEVEL).pow(2);
    (0..steps.pow(3))
        .flat_map(|i| [i % steps, i / steps % steps, i / steps.pow(2)])
        .map(|step| (step as f64 * 255.0 / (steps - 1) as f64).round() as u8)
        .collect()
}

struct CachedClut {
    palette: Vec<[u8; 3]>,
    clut: Vec<u8>,
}

/// Generates the CLUT for `palette`, or reuses the last one if the palette is the
/// same. All icons and the wallpaper use the active theme, so one is enough.
fn cached_clut(palette: Vec<[u8; 3]>) -> Vec<u8> {
    static LAST: Mutex<Option<CachedClut>> = Mutex::new(None);

    // Held while generating, so many icons loading at once generate it only once.
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(cached) = &*last
        && cached.palette == palette
    {
        return cached.clut.clone();
    }
    let clut = generate_clut(&palette);
    *last = Some(CachedClut {
        palette,
        clut: clut.clone(),
    });
    clut
}

/// Look up the precomputed Hald CLUT for a built-in theme.
/// Returns `None` for themes that don't have one.
fn embedded_clut(theme: &Themes) -> Option<&'static [u8]> {
    match theme {
        Themes::Default | Themes::Wallpaper | Themes::Custom(_) => None,
        Themes::Bauhaus => Some(CLUT_BAUHAUS),
        Themes::BlackTurq => Some(CLUT_BLACK_TURQ),
        Themes::BloodRust => Some(CLUT_BLOOD_RUST),
        Themes::Boo => Some(CLUT_BOO),
        Themes::CatppuccinFrappe => Some(CLUT_CATPPUCCIN_FRAPPE),
        Themes::CatppuccinLatte => Some(CLUT_CATPPUCCIN_LATTE),
        Themes::CatppuccinMacchiato => Some(CLUT_CATPPUCCIN_MACCHIATO),
        Themes::CatppuccinMocha => Some(CLUT_CATPPUCCIN_MOCHA),
        Themes::CrimsonMoonlight => Some(CLUT_CRIMSON_MOONLIGHT),
        Themes::Cyberpunk => Some(CLUT_CYBERPUNK),
        Themes::DesertPower => Some(CLUT_DESERT_POWER),
        Themes::Deus => Some(CLUT_DEUS),
        Themes::Dracula => Some(CLUT_DRACULA),
        Themes::Eldritch => Some(CLUT_ELDRITCH),
        Themes::Ethereal => Some(CLUT_ETHEREAL),
        Themes::EverforestDarkHard => Some(CLUT_EVERFOREST_DARK_HARD),
        Themes::EverforestDarkMedium => Some(CLUT_EVERFOREST_DARK_MEDIUM),
        Themes::EverforestDarkSoft => Some(CLUT_EVERFOREST_DARK_SOFT),
        Themes::EverforestLightHard => Some(CLUT_EVERFOREST_LIGHT_HARD),
        Themes::EverforestLightMedium => Some(CLUT_EVERFOREST_LIGHT_MEDIUM),
        Themes::EverforestLightSoft => Some(CLUT_EVERFOREST_LIGHT_SOFT),
        Themes::ForestStream => Some(CLUT_FOREST_STREAM),
        Themes::GruvboxDarkHard => Some(CLUT_GRUVBOX_DARK_HARD),
        Themes::GruvboxDarkMedium => Some(CLUT_GRUVBOX_DARK_MEDIUM),
        Themes::GruvboxDarkSoft => Some(CLUT_GRUVBOX_DARK_SOFT),
        Themes::GruvboxLightHard => Some(CLUT_GRUVBOX_LIGHT_HARD),
        Themes::GruvboxLightMedium => Some(CLUT_GRUVBOX_LIGHT_MEDIUM),
        Themes::GruvboxLightSoft => Some(CLUT_GRUVBOX_LIGHT_SOFT),
        Themes::Hackerman => Some(CLUT_HACKERMAN),
        Themes::InkyPinky => Some(CLUT_INKY_PINKY),
        Themes::KanagawaDragon => Some(CLUT_KANAGAWA_DRAGON),
        Themes::KanagawaLotus => Some(CLUT_KANAGAWA_LOTUS),
        Themes::KanagawaWave => Some(CLUT_KANAGAWA_WAVE),
        Themes::LuciusDark => Some(CLUT_LUCIUS_DARK),
        Themes::LuciusLight => Some(CLUT_LUCIUS_LIGHT),
        Themes::Miasma => Some(CLUT_MIASMA),
        Themes::MonokaiClassic => Some(CLUT_MONOKAI_CLASSIC),
        Themes::Nightfox => Some(CLUT_NIGHTFOX),
        Themes::NordDark => Some(CLUT_NORD_DARK),
        Themes::NordLight => Some(CLUT_NORD_LIGHT),
        Themes::OceanicNext => Some(CLUT_OCEANIC_NEXT),
        Themes::OneDark => Some(CLUT_ONE_DARK),
        Themes::OsakaJade => Some(CLUT_OSAKA_JADE),
        Themes::Poimandres => Some(CLUT_POIMANDRES),
        Themes::Radioactive => Some(CLUT_RADIOACTIVE),
        Themes::Retro82 => Some(CLUT_RETRO_82),
        Themes::RosePine => Some(CLUT_ROSE_PINE),
        Themes::RosePineDawn => Some(CLUT_ROSE_PINE_DAWN),
        Themes::RosePineMoon => Some(CLUT_ROSE_PINE_MOON),
        Themes::Saga => Some(CLUT_SAGA),
        Themes::Seoul => Some(CLUT_SEOUL),
        Themes::SolarizedDark => Some(CLUT_SOLARIZED_DARK),
        Themes::SolarizedLight => Some(CLUT_SOLARIZED_LIGHT),
        Themes::Solitude => Some(CLUT_SOLITUDE),
        Themes::SpaceDuck => Some(CLUT_SPACE_DUCK),
        Themes::SunsetCloud => Some(CLUT_SUNSET_CLOUD),
        Themes::Synthwave84 => Some(CLUT_SYNTHWAVE_84),
        Themes::TokyoNight => Some(CLUT_TOKYO_NIGHT),
        Themes::TokyoNightStorm => Some(CLUT_TOKYO_NIGHT_STORM),
        Themes::TokyoNightLight => Some(CLUT_TOKYO_NIGHT_LIGHT),
        Themes::Varda => Some(CLUT_VARDA),
    }
}

/// Hald CLUT level used for all precomputed CLUTs.
pub const HALD_LEVEL: u8 = 8;

/// Image dimensions for a level-8 Hald CLUT (8^3 = 512).
pub const HALD8_DIM: u32 = 512;

/// Result of a successful palette remap operation.
pub struct RemapResult {
    pub buf: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl From<RgbaImage> for RemapResult {
    fn from(img: RgbaImage) -> Self {
        let (width, height) = img.dimensions();
        Self {
            buf: img.into_raw(),
            width,
            height,
        }
    }
}

/// Replaces an image's own colors with shades of `tint`.
#[derive(Debug, Clone, Copy)]
pub struct Monochrome {
    /// 0.0 leaves the image as it is, 1.0 removes all of its own color.
    pub strength: f64,
    pub tint: [u8; 3],
}

/// Recolor an image file to a theme's palette.
///
/// Returns `None` if:
/// - The theme has no CLUT (see [`has_clut`])
/// - The image cannot be opened
/// - The operation was cancelled
pub fn apply_theme_filter(
    path: &Path,
    theme: &Themes,
    strength: f64,
    contrast_adjustment: f64,
    monochrome: Option<Monochrome>,
    cancel: &AtomicBool,
) -> Option<RemapResult> {
    let clut_bytes = theme_clut(theme)?;

    if cancel.load(Ordering::Relaxed) {
        return None;
    }

    let hald_clut = load_clut(clut_bytes);

    let img = decode_pixbuf_rgba(path)?;
    let img = recolor(img, &hald_clut, strength, contrast_adjustment, monochrome);

    if cancel.load(Ordering::Relaxed) {
        return None;
    }

    Some(img.into())
}

fn recolor(
    mut img: RgbaImage,
    hald_clut: &ImageBuffer<Rgb<u8>, Vec<u8>>,
    strength: f64,
    contrast_adjustment: f64,
    monochrome: Option<Monochrome>,
) -> RgbaImage {
    if let Some(Monochrome { strength, tint }) = monochrome {
        apply_monochrome(img.as_mut(), tint, strength);
    }

    let original = if strength < 1.0 {
        Some(img.clone())
    } else {
        None
    };

    correct_image(&mut img, hald_clut);

    adjust_contrast(img.as_mut(), contrast_adjustment);

    if let Some(original) = original {
        blend_buffers(img.as_mut(), original.as_raw(), strength);
    }

    img
}

/// Recolor an image that's already loaded to a theme's palette.
///
/// Returns `None` if the theme has no CLUT (see [`has_clut`]).
pub fn apply_theme_filter_to_pixbuf(
    pixbuf: &Pixbuf,
    theme: &Themes,
    strength: f64,
    contrast_adjustment: f64,
    monochrome: Option<Monochrome>,
) -> Option<RemapResult> {
    let hald_clut = load_clut(theme_clut(theme)?);
    let img = pixbuf_to_rgba(pixbuf)?;

    Some(recolor(img, &hald_clut, strength, contrast_adjustment, monochrome).into())
}

/// Decode an image file to RGBA using gdk-pixbuf.
pub fn decode_pixbuf_rgba(path: &Path) -> Option<RgbaImage> {
    pixbuf_to_rgba(&Pixbuf::from_file(path).ok()?)
}

fn pixbuf_to_rgba(pixbuf: &Pixbuf) -> Option<RgbaImage> {
    let width = pixbuf.width() as u32;
    let height = pixbuf.height() as u32;
    let n_channels = pixbuf.n_channels() as u32;
    let rowstride = pixbuf.rowstride() as u32;
    let has_alpha = pixbuf.has_alpha();
    let pixels = unsafe { pixbuf.pixels() };

    let mut rgba_buf = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        let row_offset = (y * rowstride) as usize;
        for x in 0..width {
            let src = row_offset + (x * n_channels) as usize;
            let dst = ((y * width + x) * 4) as usize;

            rgba_buf[dst] = pixels[src]; // R
            rgba_buf[dst + 1] = pixels[src + 1]; // G
            rgba_buf[dst + 2] = pixels[src + 2]; // B
            rgba_buf[dst + 3] = if has_alpha { pixels[src + 3] } else { 255 };
        }
    }

    RgbaImage::from_raw(width, height, rgba_buf)
}

fn load_clut(bytes: Cow<'_, [u8]>) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    ImageBuffer::from_raw(HALD8_DIM, HALD8_DIM, bytes.into_owned()).expect("CLUT data is invalid")
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    (a as f64 + (b as f64 - a as f64) * t).clamp(0.0, 255.0) as u8
}

fn blend_buffers(dst: &mut [u8], src: &[u8], t: f64) {
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        *d = lerp_u8(*s, *d, t);
    }
}

/// Render a paintable to pixels via snapshot, apply the CLUT, return a new texture.
pub fn snapshot_and_recolor(
    paintable: &gtk::IconPaintable,
    color_theme: &Themes,
) -> Option<gtk::gdk::Texture> {
    use gtk::graphene;
    use gtk::prelude::PaintableExt;

    let w = paintable.intrinsic_width().max(48) as f64;
    let h = paintable.intrinsic_height().max(48) as f64;

    let snapshot = gtk::Snapshot::new();
    paintable.snapshot(snapshot.upcast_ref::<gtk::gdk::Snapshot>(), w, h);
    let node = snapshot.to_node()?;

    // Simpler approach: use CairoRenderer which doesn't need a surface
    let renderer = gtk::gsk::CairoRenderer::new();
    renderer.realize(None::<&gtk::gdk::Surface>).ok()?;

    let rect = graphene::Rect::new(0.0, 0.0, w as f32, h as f32);
    let texture = renderer.render_texture(&node, Some(&rect));
    renderer.unrealize();

    let width = texture.width() as u32;
    let height = texture.height() as u32;
    let stride = width * 4;
    let mut pixels = vec![0u8; (stride * height) as usize];
    texture.download(&mut pixels, stride as usize);

    // Build an RgbaImage from the downloaded pixels and apply the CLUT
    let mut img = RgbaImage::from_raw(width, height, pixels)?;
    let hald_clut = load_clut(theme_clut(color_theme)?);
    correct_image(&mut img, &hald_clut);

    rgba_to_texture(img.as_raw(), width, height)
}

pub fn rgba_to_texture(buf: &[u8], width: u32, height: u32) -> Option<gtk::gdk::Texture> {
    let bytes = gtk::glib::Bytes::from(buf);
    let texture = gtk::gdk::MemoryTexture::new(
        width as i32,
        height as i32,
        gtk::gdk::MemoryFormat::R8g8b8a8,
        &bytes,
        (width * 4) as usize,
    );
    Some(texture.upcast())
}

/// Adjust contrast of an RGBA buffer in-place.
/// `factor` > 1.0 increases contrast, < 1.0 decreases it.
/// 1.0 is no change.
fn adjust_contrast(buf: &mut [u8], factor: f64) {
    if factor == 1.0 {
        return;
    }
    for chunk in buf.chunks_exact_mut(4) {
        chunk[0] =
            ((((chunk[0] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        chunk[1] =
            ((((chunk[1] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        chunk[2] =
            ((((chunk[2] as f64 / 255.0) - 0.5) * factor + 0.5) * 255.0).clamp(0.0, 255.0) as u8;
        // leave alpha (chunk[3]) untouched
    }
}

/// Desaturate toward a tint color.
/// `factor` 0.0 = no change, 1.0 = fully desaturated and tinted.
fn apply_monochrome(buf: &mut [u8], tint: [u8; 3], factor: f64) {
    for chunk in buf.chunks_exact_mut(4) {
        // Rec. 709 luminance
        let luma = (chunk[0] as f32 * 0.2126 + chunk[1] as f32 * 0.7152 + chunk[2] as f32 * 0.0722)
            .clamp(0.0, 255.0);

        // Blend tint color by luma (preserves light/dark variation)
        let tinted_r = tint[0] as f32 * (luma / 255.0);
        let tinted_g = tint[1] as f32 * (luma / 255.0);
        let tinted_b = tint[2] as f32 * (luma / 255.0);

        chunk[0] = lerp_u8(chunk[0], tinted_r as u8, factor);
        chunk[1] = lerp_u8(chunk[1], tinted_g as u8, factor);
        chunk[2] = lerp_u8(chunk[2], tinted_b as u8, factor);
        // alpha untouched
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_images_are_recolored_only_with_a_clut() {
        let pixbuf = Pixbuf::new(gtk::gdk_pixbuf::Colorspace::Rgb, false, 8, 3, 2).unwrap();
        pixbuf.fill(0xff00ffff);

        assert!(apply_theme_filter_to_pixbuf(&pixbuf, &Themes::Default, 1.0, 1.0, None).is_none());

        let result =
            apply_theme_filter_to_pixbuf(&pixbuf, &Themes::CatppuccinMocha, 1.0, 1.0, None)
                .unwrap();
        assert_eq!((result.width, result.height), (3, 2));
        assert_eq!(result.buf.len(), 3 * 2 * 4);
        assert_ne!(result.buf[..3], [255, 0, 255]);
        assert_eq!(result.buf[3], 255);
    }

    #[test]
    fn clut_strength_works_like_the_filter_strength() {
        let theme = Themes::CatppuccinMocha;
        assert!(theme_hald_clut(&Themes::Default, 1.0).is_none());
        assert!(theme_hald_clut(&theme, 1.0).unwrap() == embedded_clut(&theme).unwrap());

        let original = RgbaImage::from_fn(16, 16, |x, y| {
            image::Rgba([x as u8 * 17, y as u8 * 17, (x * y) as u8, 255])
        });
        for strength in [0.0, 0.5] {
            let clut = load_clut(Cow::Owned(theme_hald_clut(&theme, strength).unwrap()));
            let mut actual = original.clone();
            correct_image(&mut actual, &clut);
            let full = load_clut(theme_clut(&theme).unwrap());
            let expected = recolor(original.clone(), &full, strength, 1.0, None);
            for (a, e) in actual.as_raw().iter().zip(expected.as_raw()) {
                assert!(a.abs_diff(*e) <= 6, "{a} should be about {e}");
            }
        }
    }

    #[test]
    fn generated_cluts_match_the_embedded_ones() {
        let theme = Themes::CatppuccinMocha;
        let palette = palette_rgb(&theme_definition(&theme).unwrap());
        assert!(cached_clut(palette) == embedded_clut(&theme).unwrap());
    }
}
