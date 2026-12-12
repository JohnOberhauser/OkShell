use crate::json_struct::{ThemedColor, color};

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn parse_hex(hex: &str) -> [f32; 3] {
    let h = hex.trim_start_matches('#');
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 / 255.0;
    [ch(0), ch(2), ch(4)]
}

/// Formats sRGB channels (0.0–1.0) as `#RRGGBB`.
fn to_hex(rgb: [f32; 3]) -> String {
    let [r, g, b] = rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

// ---- OKLab (used for mixing) ------------------------------------------------

fn to_oklab(rgb: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(srgb_to_linear);

    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();

    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

fn from_oklab(lab: [f32; 3]) -> [f32; 3] {
    let [ll, a, b] = lab;

    let l = (ll + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m = (ll - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s = (ll - 0.0894841775 * a - 1.2914855480 * b).powi(3);

    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
    .map(|c| linear_to_srgb(c.clamp(0.0, 1.0)))
}

/// Blend `accent` into `base` by `t` (0.0 = base, 1.0 = accent) in OKLab.
/// Returns the hex string so it can feed `color()` or `tc()`.
pub fn mix_hex(base: &str, accent: &str, t: f32) -> String {
    let a = to_oklab(parse_hex(base));
    let b = to_oklab(parse_hex(accent));
    let t = t.clamp(0.0, 1.0);

    let lab = [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ];

    to_hex(from_oklab(lab))
}

/// Single-value version, matches `color()`.
pub fn mix(base: &str, accent: &str, t: f32) -> ThemedColor {
    color(&mix_hex(base, accent, t))
}

// ---- CIELAB (used for tone) -------------------------------------------------
//
// Material 3's "tone" is CIELAB L* (0 = black, 100 = white), so tone shifts are done
// here rather than in OKLab, keeping Material's tone offsets meaningful.

/// D65 reference white.
const WHITE: [f32; 3] = [0.95047, 1.0, 1.08883];

/// Tolerance for floating-point error at the edges of the sRGB gamut.
const GAMUT_EPSILON: f32 = 1e-4;

const LAB_DELTA: f32 = 6.0 / 29.0;

fn lab_f(t: f32) -> f32 {
    if t > LAB_DELTA.powi(3) {
        t.cbrt()
    } else {
        t / (3.0 * LAB_DELTA * LAB_DELTA) + 4.0 / 29.0
    }
}

fn lab_f_inv(t: f32) -> f32 {
    if t > LAB_DELTA {
        t.powi(3)
    } else {
        3.0 * LAB_DELTA * LAB_DELTA * (t - 4.0 / 29.0)
    }
}

fn to_lab(rgb: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = rgb.map(srgb_to_linear);

    let x = 0.4124564 * r + 0.3575761 * g + 0.1804375 * b;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = 0.0193339 * r + 0.1191920 * g + 0.9503041 * b;

    let fx = lab_f(x / WHITE[0]);
    let fy = lab_f(y / WHITE[1]);
    let fz = lab_f(z / WHITE[2]);

    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIELAB to *linear* sRGB, unclamped, so callers can check the gamut.
fn lab_to_linear(lab: [f32; 3]) -> [f32; 3] {
    let [l, a, b] = lab;
    let fy = (l + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;

    let x = WHITE[0] * lab_f_inv(fx);
    let y = WHITE[1] * lab_f_inv(fy);
    let z = WHITE[2] * lab_f_inv(fz);

    [
        3.2404542 * x - 1.5371385 * y - 0.4985314 * z,
        -0.9692660 * x + 1.8760108 * y + 0.0415560 * z,
        0.0556434 * x - 0.2040259 * y + 1.0572252 * z,
    ]
}

fn in_gamut(linear: [f32; 3]) -> bool {
    linear
        .iter()
        .all(|&c| (-GAMUT_EPSILON..=1.0 + GAMUT_EPSILON).contains(&c))
}

/// Rebuild a color at tone `target_l`, keeping its hue and chroma.
///
/// If the result is outside sRGB, chroma is reduced (hue and tone kept) until it fits,
/// rather than clipping channels, which would distort the hue.
fn with_tone(rgb: [f32; 3], target_l: f32) -> String {
    let [_, a, b] = to_lab(rgb);
    let target_l = target_l.clamp(0.0, 100.0);

    // Largest chroma scale (0–1) that keeps the color inside sRGB.
    let scale = if in_gamut(lab_to_linear([target_l, a, b])) {
        1.0
    } else {
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..20 {
            let mid = (lo + hi) / 2.0;
            if in_gamut(lab_to_linear([target_l, a * mid, b * mid])) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    };

    let linear = lab_to_linear([target_l, a * scale, b * scale]);
    to_hex(linear.map(|c| linear_to_srgb(c.clamp(0.0, 1.0))))
}

/// Shift a color's tone (CIELAB L*) by `delta`, keeping its hue and chroma.
/// Tone is clamped to 0–100.
pub fn shift_tone_hex(hex: &str, delta: f32) -> String {
    let rgb = parse_hex(hex);
    if delta == 0.0 {
        return to_hex(rgb);
    }
    with_tone(rgb, to_lab(rgb)[0] + delta)
}

/// Single-value version, matches `color()`.
pub fn shift_tone(hex: &str, delta: f32) -> ThemedColor {
    color(&shift_tone_hex(hex, delta))
}

/// A color's tone (CIELAB L*, 0 = black, 100 = white).
pub fn tone_of(hex: &str) -> f32 {
    to_lab(parse_hex(hex))[0]
}

/// Set a color's tone (CIELAB L*, 0–100) to an absolute value, keeping its hue and chroma.
/// This is how Material 3 derives roles like `primary_fixed` (tone 90) from an accent.
pub fn set_tone_hex(hex: &str, tone: f32) -> String {
    with_tone(parse_hex(hex), tone)
}

/// Single-value version, matches `color()`.
pub fn set_tone(hex: &str, tone: f32) -> ThemedColor {
    color(&set_tone_hex(hex, tone))
}

// ---- Contrast ---------------------------------------------------------------

/// WCAG relative luminance (0.0–1.0).
fn luminance(rgb: [f32; 3]) -> f32 {
    let [r, g, b] = rgb.map(srgb_to_linear);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast ratio between two colors (1.0–21.0).
pub fn contrast_ratio(a: &str, b: &str) -> f32 {
    let la = luminance(parse_hex(a));
    let lb = luminance(parse_hex(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Picks whichever of `light` or `dark` contrasts more with `background`.
/// Used for `on_*` roles, so text stays readable on both strong and pastel accents.
pub fn on_color_hex(background: &str, light: &str, dark: &str) -> String {
    let pick = if contrast_ratio(background, light) >= contrast_ratio(background, dark) {
        light
    } else {
        dark
    };
    to_hex(parse_hex(pick))
}

/// Single-value version, matches `color()`.
pub fn on_color(background: &str, light: &str, dark: &str) -> ThemedColor {
    color(&on_color_hex(background, light, dark))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hex: &str) -> f32 {
        to_lab(parse_hex(hex))[0]
    }

    #[test]
    fn zero_shift_round_trips() {
        for hex in [
            "#101318", "#F2ECBC", "#ECEFF4", "#E37B66", "#000000", "#FFFFFF",
        ] {
            assert_eq!(shift_tone_hex(hex, 0.0), hex);
        }
    }

    #[test]
    fn shifts_tone_by_requested_amount() {
        let base = "#101318";
        let diff = tone(&shift_tone_hex(base, 16.0)) - tone(base);
        assert!((diff - 16.0).abs() < 0.6, "tone moved by {diff}");
    }

    #[test]
    fn clamps_at_black_and_white() {
        assert_eq!(shift_tone_hex("#FFFFFF", 10.0), "#FFFFFF");
        assert_eq!(shift_tone_hex("#000000", -10.0), "#000000");
    }

    #[test]
    fn keeps_hue_when_reducing_chroma() {
        // A saturated red pushed near white must stay reddish, not clip toward pink/white.
        let [_, a, b] = to_lab(parse_hex(&shift_tone_hex("#E82424", 40.0)));
        assert!(a > 0.0 && a > b.abs(), "a={a} b={b}");
    }

    #[test]
    fn set_tone_hits_target() {
        for target in [10.0, 30.0, 80.0, 90.0] {
            let t = tone(&set_tone_hex("#E37B66", target));
            assert!((t - target).abs() < 0.6, "wanted {target}, got {t}");
        }
    }

    #[test]
    fn contrast_ratio_extremes() {
        assert!((contrast_ratio("#000000", "#FFFFFF") - 21.0).abs() < 0.01);
        assert!((contrast_ratio("#777777", "#777777") - 1.0).abs() < 0.001);
    }

    #[test]
    fn on_color_picks_higher_contrast() {
        // Pastel Nord tertiary: dark text wins. Strong Bauhaus primary: dark bg color wins.
        assert_eq!(on_color_hex("#8FBCBB", "#ECEFF4", "#2E3440"), "#2E3440");
        assert_eq!(on_color_hex("#E37B66", "#EAEFF5", "#101318"), "#101318");
    }

    #[test]
    fn mix_endpoints() {
        assert_eq!(mix_hex("#101318", "#E37B66", 0.0), "#101318");
        assert_eq!(mix_hex("#101318", "#E37B66", 1.0), "#E37B66");
    }
}
