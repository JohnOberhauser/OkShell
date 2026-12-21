//! What a theme picks by hand, whether it is built in or made by the user.

use crate::color_math::tone_of;
use crate::theme_roles::{Base16Hues, StaticTheme, ThemeRoles};
use okshell_config::schema::theme::{Base16Hue, CustomTheme, RoleOverrides, ThemeRole};
use std::collections::BTreeMap;

/// One named color of a theme's palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteColor {
    /// The name used in the config, e.g. `BRIGHT_RED`.
    pub name: String,
    pub hex: String,
}

impl PaletteColor {
    /// The name shown in the UI, e.g. "Bright Red". Like theme names, color
    /// names aren't translated.
    pub fn label(&self) -> String {
        self.name
            .split('_')
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => {
                        first.to_uppercase().to_string() + &chars.as_str().to_lowercase()
                    }
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Debug, Clone)]
pub struct ThemeDefinition {
    /// Every color, in declaration order, including ones no role uses.
    pub palette: Vec<PaletteColor>,
    /// Has every role.
    roles: BTreeMap<ThemeRole, PaletteColor>,
    /// Has every hue.
    hues: BTreeMap<Base16Hue, PaletteColor>,
    container_tint: Option<PaletteColor>,
    is_dark_mode: bool,
}

impl ThemeDefinition {
    /// Looks up a palette color by its config name, ignoring case.
    pub fn palette_color(&self, name: &str) -> Option<&PaletteColor> {
        self.palette
            .iter()
            .find(|color| color.name.eq_ignore_ascii_case(name))
    }

    /// The palette color `role` uses unless the user overrides it.
    pub fn default_color(&self, role: ThemeRole) -> &PaletteColor {
        &self.roles[&role]
    }

    /// This theme with the user's overrides applied. Overrides naming an unknown
    /// color are ignored.
    pub fn with_overrides(mut self, overrides: Option<&RoleOverrides>) -> Self {
        let mut base_changed = false;

        for (role, name) in overrides.into_iter().flatten() {
            let Some(color) = self.palette_color(name).cloned() else {
                continue;
            };
            self.roles.insert(*role, color);
            match role {
                ThemeRole::Surface => {
                    base_changed = true;
                    // The tint was picked for the theme's own surface.
                    self.container_tint = None;
                }
                ThemeRole::OnSurface => base_changed = true,
                _ => {}
            }
        }

        if base_changed {
            self.is_dark_mode = is_dark(&self.roles);
        }
        self
    }

    pub fn roles(&self) -> ThemeRoles<'_> {
        let hex = |role| self.roles[&role].hex.as_str();
        ThemeRoles {
            is_dark_mode: self.is_dark_mode,
            surface: hex(ThemeRole::Surface),
            on_surface: hex(ThemeRole::OnSurface),
            on_surface_variant: hex(ThemeRole::OnSurfaceVariant),
            primary: hex(ThemeRole::Primary),
            secondary: hex(ThemeRole::Secondary),
            tertiary: hex(ThemeRole::Tertiary),
            error: hex(ThemeRole::Error),
            outline: hex(ThemeRole::Outline),
            outline_variant: hex(ThemeRole::OutlineVariant),
            container_tint: self.container_tint.as_ref().map(|color| color.hex.as_str()),
        }
    }

    pub fn hues(&self) -> Base16Hues<'_> {
        let hex = |hue| self.hues[&hue].hex.as_str();
        Base16Hues {
            red: hex(Base16Hue::Red),
            orange: hex(Base16Hue::Orange),
            yellow: hex(Base16Hue::Yellow),
            green: hex(Base16Hue::Green),
            cyan: hex(Base16Hue::Cyan),
            blue: hex(Base16Hue::Blue),
            purple: hex(Base16Hue::Purple),
            brown: hex(Base16Hue::Brown),
        }
    }

    /// A theme file's contents that look the same as this theme.
    pub fn to_custom(&self, name: String) -> CustomTheme {
        CustomTheme {
            name: Some(name),
            palette: self
                .palette
                .iter()
                .map(|color| (color.name.clone(), color.hex.clone()))
                .collect(),
            roles: names(&self.roles),
            container_tint: self.container_tint.as_ref().map(|color| color.name.clone()),
            base16: names(&self.hues),
        }
    }

    /// `None` if the theme lacks a role or hue, or uses a color that isn't in its
    /// palette. Loading theme files already rules that out.
    pub(crate) fn from_custom(theme: &CustomTheme) -> Option<Self> {
        let color = |name: &String| {
            Some(PaletteColor {
                name: name.clone(),
                hex: theme.palette.get(name)?.clone(),
            })
        };
        let roles = ThemeRole::all()
            .iter()
            .map(|role| Some((*role, color(theme.roles.get(role)?)?)))
            .collect::<Option<_>>()?;
        let hues = Base16Hue::all()
            .iter()
            .map(|hue| Some((*hue, color(theme.base16.get(hue)?)?)))
            .collect::<Option<_>>()?;
        Some(Self {
            palette: theme
                .palette
                .iter()
                .map(|(name, hex)| PaletteColor {
                    name: name.clone(),
                    hex: hex.clone(),
                })
                .collect(),
            is_dark_mode: is_dark(&roles),
            roles,
            hues,
            container_tint: theme.container_tint.as_ref().and_then(color),
        })
    }
}

impl From<&StaticTheme> for ThemeDefinition {
    fn from(theme: &StaticTheme) -> Self {
        // Built-in themes refer to colors by constant, so the name has to be
        // found again. A test checks that all of them are in the palette.
        let color = |hex: &str| PaletteColor {
            name: theme
                .palette
                .iter()
                .find(|(_, palette_hex)| *palette_hex == hex)
                .map_or(hex, |(name, _)| *name)
                .to_string(),
            hex: hex.to_string(),
        };
        Self {
            palette: theme
                .palette
                .iter()
                .map(|(name, hex)| PaletteColor {
                    name: name.to_string(),
                    hex: hex.to_string(),
                })
                .collect(),
            roles: ThemeRole::all()
                .iter()
                .map(|role| (*role, color(theme.roles.get(*role))))
                .collect(),
            hues: Base16Hue::all()
                .iter()
                .map(|hue| (*hue, color(theme.hues.get(*hue))))
                .collect(),
            container_tint: theme.roles.container_tint.map(color),
            is_dark_mode: theme.roles.is_dark_mode,
        }
    }
}

/// Dark themes have light text on a darker surface.
fn is_dark(roles: &BTreeMap<ThemeRole, PaletteColor>) -> bool {
    tone_of(&roles[&ThemeRole::Surface].hex) < tone_of(&roles[&ThemeRole::OnSurface].hex)
}

fn names<K: Copy + Ord>(colors: &BTreeMap<K, PaletteColor>) -> BTreeMap<K, String> {
    colors
        .iter()
        .map(|(key, color)| (*key, color.name.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_label_is_readable() {
        let label = |name: &str| {
            PaletteColor {
                name: name.to_string(),
                hex: String::new(),
            }
            .label()
        };
        assert_eq!(label("SKY"), "Sky");
        assert_eq!(label("BRIGHT_RED"), "Bright Red");
        assert_eq!(label("LIGHT0_HARD"), "Light0 Hard");
        assert_eq!(label("écru"), "Écru");
    }
}
