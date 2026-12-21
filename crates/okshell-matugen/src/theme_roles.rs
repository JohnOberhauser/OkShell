//! Builds a full Material 3 `Colors` set from a handful of hand-picked theme colors.
//!
//! Each theme only chooses its identity colors (`ThemeRoles`). Every other role is
//! derived here using Material 3's tone rules (2021 spec, material-color-utilities
//! `color_spec_2021`), so all themes get consistent spacing, ordering and contrast.
//!
//! The base16 greyscale ramp (`base00`–`base07`) is derived the same way; only the
//! eight base16 hues are picked by hand (`Base16Hues`).
//!
//! "Tone" is perceptual lightness (CIELAB L*, 0 = black, 100 = white). Deriving a role
//! by tone keeps the source color's hue and chroma.

use crate::color_math::{mix, on_color, set_tone, shift_tone, tone_of};
use crate::json_struct::{Base16, Colors, ThemedColor, color};
use okshell_config::schema::theme::{RoleOverrides, ThemeRole};

/// The colors a theme picks by hand. Everything else is derived from these.
#[derive(Debug, Clone, Copy)]
pub struct ThemeRoles {
    pub is_dark_mode: bool,
    /// Main background. Surfaces and inverse roles are derived from it.
    pub surface: &'static str,
    /// Main text color.
    pub on_surface: &'static str,
    /// Secondary text color (captions, icons).
    pub on_surface_variant: &'static str,
    pub primary: &'static str,
    pub secondary: &'static str,
    pub tertiary: &'static str,
    pub error: &'static str,
    /// Borders and dividers. Hand-picked because themes differ a lot in how subtle or
    /// vibrant their borders should be.
    pub outline: &'static str,
    /// Subtler borders and dividers.
    pub outline_variant: &'static str,
    /// Optional hue for the surface containers. When set, containers use this color's
    /// hue and chroma at the usual container tones, instead of the surface's own hue.
    /// Useful when the surface has no hue of its own (e.g. pure black).
    pub container_tint: Option<&'static str>,
}

impl ThemeRoles {
    pub fn get(&self, role: ThemeRole) -> &'static str {
        let mut roles = *self;
        roles.get_mut(role)
    }

    fn get_mut(&mut self, role: ThemeRole) -> &mut &'static str {
        match role {
            ThemeRole::Primary => &mut self.primary,
            ThemeRole::Secondary => &mut self.secondary,
            ThemeRole::Tertiary => &mut self.tertiary,
            ThemeRole::Error => &mut self.error,
            ThemeRole::Surface => &mut self.surface,
            ThemeRole::OnSurface => &mut self.on_surface,
            ThemeRole::OnSurfaceVariant => &mut self.on_surface_variant,
            ThemeRole::Outline => &mut self.outline,
            ThemeRole::OutlineVariant => &mut self.outline_variant,
        }
    }
}

/// The eight base16 hues (`base08`–`base0F`), picked by hand from the theme's palette.
pub struct Base16Hues {
    pub red: &'static str,
    pub orange: &'static str,
    pub yellow: &'static str,
    pub green: &'static str,
    pub cyan: &'static str,
    pub blue: &'static str,
    pub purple: &'static str,
    pub brown: &'static str,
}

// ---- Tones ------------------------------------------------------------------

/// Tones that differ between dark and light mode.
struct ModeTones {
    // Offsets relative to the theme's own `surface`. Hand-made themes don't sit at
    // Material's surface tone (6 dark, 98 light), so these keep Material's *spacing*
    // around whatever surface the theme uses.
    container_lowest: f32,
    container_low: f32,
    container: f32,
    container_high: f32,
    container_highest: f32,
    dim: f32,
    bright: f32,
    surface_variant: f32,

    // Absolute tones, straight from the spec.
    inverse_surface: f32,
    inverse_on_surface: f32,
    inverse_primary: f32,

    // Not from the spec: containers are the accent blended into `surface` by this much,
    // giving a faded look rather than Material's solid tone-30 / tone-90 containers.
    container_mix: f32,

    // Not from the spec: the base16 comment color (`base03`) is `surface` blended toward
    // `on_surface` by this much. Light themes need more blending to stay readable.
    comment_mix: f32,
}

/// Material 3 dark tones: surface 6, lowest 4, low 10, container 12, high 17, highest 22,
/// dim 6, bright 24, surface_variant 30.
const DARK: ModeTones = ModeTones {
    container_lowest: -2.0,
    container_low: 4.0,
    container: 6.0,
    container_high: 11.0,
    container_highest: 16.0,
    dim: 0.0,
    bright: 18.0,
    surface_variant: 24.0,

    inverse_surface: 90.0,
    inverse_on_surface: 20.0,
    inverse_primary: 40.0,

    container_mix: 0.20,

    comment_mix: 0.45,
};

/// Material 3 light tones: surface 98, lowest 100, low 96, container 94, high 92,
/// highest 90, dim 87, bright 98, surface_variant 90.
const LIGHT: ModeTones = ModeTones {
    container_lowest: 2.0,
    container_low: -2.0,
    container: -4.0,
    container_high: -6.0,
    container_highest: -8.0,
    dim: -11.0,
    bright: 0.0,
    surface_variant: -8.0,

    inverse_surface: 20.0,
    inverse_on_surface: 95.0,
    inverse_primary: 80.0,

    container_mix: 0.25,

    comment_mix: 0.60,
};

/// Fixed roles use the same tones in dark and light mode.
const FIXED: f32 = 90.0;
const FIXED_DIM: f32 = 80.0;
const ON_FIXED: f32 = 10.0;
const ON_FIXED_VARIANT: f32 = 30.0;

/// base16 `base06` / `base07`: tone steps beyond `on_surface`, away from the background
/// (lighter in dark mode, darker in light mode).
const BASE16_BEYOND_TEXT_1: f32 = 4.0;
const BASE16_BEYOND_TEXT_2: f32 = 8.0;

/// Scrim and shadow are tone 0 (black) in both modes.
const BLACK: &str = "#000000";

// ---- Builder ----------------------------------------------------------------

/// A surface role `offset` tones away from `surface`, in the surface's own hue, or in
/// `container_tint`'s hue if the theme sets one.
fn surface_role(roles: &ThemeRoles, offset: f32) -> ThemedColor {
    match roles.container_tint {
        Some(tint) => set_tone(tint, tone_of(roles.surface) + offset),
        None => shift_tone(roles.surface, offset),
    }
}

/// Build every Material 3 color role from a theme's hand-picked colors.
pub fn build_colors(roles: &ThemeRoles) -> Colors {
    let t = if roles.is_dark_mode { &DARK } else { &LIGHT };
    let surface = roles.surface;
    let on_surface = roles.on_surface;

    // `on_<accent>`: the spec uses a fixed tone of the accent, which assumes the accent
    // sits at Material's own tone. Hand-picked accents can be any lightness, so pick
    // whichever of the theme's text or background color contrasts more instead.
    let on_accent = |accent: &str| on_color(accent, on_surface, surface);
    let container = |accent: &str| mix(surface, accent, t.container_mix);
    let on_container = |accent: &str| color(accent);

    Colors {
        // Surfaces.
        surface: color(surface),
        on_surface: color(on_surface),
        surface_variant: surface_role(roles, t.surface_variant),
        on_surface_variant: color(roles.on_surface_variant),
        surface_container_lowest: surface_role(roles, t.container_lowest),
        surface_container_low: surface_role(roles, t.container_low),
        surface_container: surface_role(roles, t.container),
        surface_container_high: surface_role(roles, t.container_high),
        surface_container_highest: surface_role(roles, t.container_highest),
        surface_dim: surface_role(roles, t.dim),
        surface_bright: surface_role(roles, t.bright),
        background: color(surface),
        on_background: color(on_surface),

        // Outlines.
        outline: color(roles.outline),
        outline_variant: color(roles.outline_variant),

        // Inverse.
        inverse_surface: set_tone(surface, t.inverse_surface),
        inverse_on_surface: set_tone(surface, t.inverse_on_surface),
        inverse_primary: set_tone(roles.primary, t.inverse_primary),

        // Primary.
        primary: color(roles.primary),
        on_primary: on_accent(roles.primary),
        primary_container: container(roles.primary),
        on_primary_container: on_container(roles.primary),
        primary_fixed: set_tone(roles.primary, FIXED),
        primary_fixed_dim: set_tone(roles.primary, FIXED_DIM),
        on_primary_fixed: set_tone(roles.primary, ON_FIXED),
        on_primary_fixed_variant: set_tone(roles.primary, ON_FIXED_VARIANT),
        surface_tint: color(roles.primary),
        source_color: color(roles.primary),

        // Secondary.
        secondary: color(roles.secondary),
        on_secondary: on_accent(roles.secondary),
        secondary_container: container(roles.secondary),
        on_secondary_container: on_container(roles.secondary),
        secondary_fixed: set_tone(roles.secondary, FIXED),
        secondary_fixed_dim: set_tone(roles.secondary, FIXED_DIM),
        on_secondary_fixed: set_tone(roles.secondary, ON_FIXED),
        on_secondary_fixed_variant: set_tone(roles.secondary, ON_FIXED_VARIANT),

        // Tertiary.
        tertiary: color(roles.tertiary),
        on_tertiary: on_accent(roles.tertiary),
        tertiary_container: container(roles.tertiary),
        on_tertiary_container: on_container(roles.tertiary),
        tertiary_fixed: set_tone(roles.tertiary, FIXED),
        tertiary_fixed_dim: set_tone(roles.tertiary, FIXED_DIM),
        on_tertiary_fixed: set_tone(roles.tertiary, ON_FIXED),
        on_tertiary_fixed_variant: set_tone(roles.tertiary, ON_FIXED_VARIANT),

        // Error.
        error: color(roles.error),
        on_error: on_accent(roles.error),
        error_container: container(roles.error),
        on_error_container: on_container(roles.error),

        // Overlays.
        scrim: color(BLACK),
        shadow: color(BLACK),
    }
}

/// Build the base16 palette: a greyscale ramp derived from the theme's surface and text
/// colors, plus the theme's hand-picked hues.
///
/// base16 slot meanings: 00 background, 01 lighter background (status bars, line numbers),
/// 02 selection, 03 comments, 04 dim text, 05 text, 06–07 beyond text;
/// 08 red, 09 orange, 0A yellow, 0B green, 0C cyan, 0D blue, 0E purple, 0F brown.
pub fn build_base16(roles: &ThemeRoles, hues: &Base16Hues) -> Base16 {
    let t = if roles.is_dark_mode { &DARK } else { &LIGHT };
    let surface = roles.surface;
    let on_surface = roles.on_surface;

    // Away from the background: lighter in dark mode, darker in light mode.
    let away = if roles.is_dark_mode { 1.0 } else { -1.0 };

    Base16 {
        base00: color(surface),
        base01: surface_role(roles, t.container_low),
        base02: surface_role(roles, t.container_highest),
        base03: mix(surface, on_surface, t.comment_mix),
        base04: color(roles.on_surface_variant),
        base05: color(on_surface),
        base06: shift_tone(on_surface, away * BASE16_BEYOND_TEXT_1),
        base07: shift_tone(on_surface, away * BASE16_BEYOND_TEXT_2),
        base08: color(hues.red),
        base09: color(hues.orange),
        base0a: color(hues.yellow),
        base0b: color(hues.green),
        base0c: color(hues.cyan),
        base0d: color(hues.blue),
        base0e: color(hues.purple),
        base0f: color(hues.brown),
    }
}

// ---- Palette ----------------------------------------------------------------

/// One named color of a theme's palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteColor {
    /// The name used in the config, e.g. `BRIGHT_RED`.
    pub name: &'static str,
    pub hex: &'static str,
}

impl PaletteColor {
    /// The name shown in the UI, e.g. "Bright Red". Like theme names, color
    /// names aren't translated.
    pub fn label(&self) -> String {
        self.name
            .split('_')
            .map(|word| {
                let (first, rest) = word.split_at(word.len().min(1));
                first.to_string() + &rest.to_lowercase()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Everything a static theme picks by hand.
pub struct StaticTheme {
    pub roles: ThemeRoles,
    pub hues: Base16Hues,
    /// Every named color, in declaration order, including ones no role uses.
    pub palette: &'static [PaletteColor],
}

impl StaticTheme {
    /// Looks up a palette color by its config name, ignoring case.
    pub fn palette_color(&self, name: &str) -> Option<&'static PaletteColor> {
        self.palette
            .iter()
            .find(|color| color.name.eq_ignore_ascii_case(name))
    }

    /// The palette color `role` uses unless the user overrides it.
    pub fn default_color(&self, role: ThemeRole) -> Option<&'static PaletteColor> {
        let hex = self.roles.get(role);
        self.palette.iter().find(|color| color.hex == hex)
    }

    /// The theme's roles with the user's overrides applied. Overrides naming an
    /// unknown color are ignored.
    pub fn roles_with(&self, overrides: Option<&RoleOverrides>) -> ThemeRoles {
        let mut roles = self.roles;
        let mut base_changed = false;

        for (role, name) in overrides.into_iter().flatten() {
            let Some(color) = self.palette_color(name) else {
                continue;
            };
            *roles.get_mut(*role) = color.hex;
            match role {
                ThemeRole::Surface => {
                    base_changed = true;
                    // The tint was picked for the theme's own surface.
                    roles.container_tint = None;
                }
                ThemeRole::OnSurface => base_changed = true,
                _ => {}
            }
        }

        // A light surface with dark text needs the light tones, and vice versa.
        if base_changed {
            roles.is_dark_mode = tone_of(roles.surface) < tone_of(roles.on_surface);
        }
        roles
    }
}

/// Declares a theme's full palette as named constants, plus `palette::ALL` (every color
/// with its name, in declaration order).
///
/// ```ignore
/// theme_palette! {
///     INK = "#101318",
///     PAPER = "#EAEFF5",
/// }
/// ```
macro_rules! theme_palette {
    ($($name:ident = $hex:literal),* $(,)?) => {
        #[allow(dead_code)]
        mod palette {
            use $crate::theme_roles::PaletteColor;

            $(pub const $name: &str = $hex;)*

            pub const ALL: &[PaletteColor] = &[
                $(PaletteColor { name: stringify!($name), hex: $name }),*
            ];
        }

        #[allow(unused_imports)]
        use palette::*;
    };
}

pub(crate) use theme_palette;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_label_is_readable() {
        let label = |name| PaletteColor { name, hex: "" }.label();
        assert_eq!(label("SKY"), "Sky");
        assert_eq!(label("BRIGHT_RED"), "Bright Red");
        assert_eq!(label("LIGHT0_HARD"), "Light0 Hard");
    }
}
