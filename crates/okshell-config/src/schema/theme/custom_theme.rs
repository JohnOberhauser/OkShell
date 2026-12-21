use std::collections::BTreeMap;

use indexmap::IndexMap;
use okshell_i18n::t;
use serde::{Deserialize, Serialize};

use crate::schema::theme::{RoleOverrides, ThemeRole};

/// The eight base16 hues (`base08`-`base0F`). The other base16 colors are derived
/// from the surface and text colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Base16Hue {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Brown,
}

impl Base16Hue {
    pub fn all() -> &'static [Self] {
        &[
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Cyan,
            Self::Blue,
            Self::Purple,
            Self::Brown,
        ]
    }

    pub fn label(&self) -> String {
        match self {
            Self::Red => t!("theme-hue-red"),
            Self::Orange => t!("theme-hue-orange"),
            Self::Yellow => t!("theme-hue-yellow"),
            Self::Green => t!("theme-hue-green"),
            Self::Cyan => t!("theme-hue-cyan"),
            Self::Blue => t!("theme-hue-blue"),
            Self::Purple => t!("theme-hue-purple"),
            Self::Brown => t!("theme-hue-brown"),
        }
    }
}

/// A place in a theme that uses a palette color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSlot {
    Role(ThemeRole),
    ContainerTint,
    Base16(Base16Hue),
}

impl ColorSlot {
    pub fn label(&self) -> String {
        match self {
            Self::Role(role) => role.label(),
            Self::ContainerTint => t!("theme-container-tint"),
            Self::Base16(hue) => hue.label(),
        }
    }
}

/// Why a palette color can't be renamed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenameColorError {
    Empty,
    Taken,
}

/// A user-made theme, as stored in `~/.config/okshell/themes/<id>.yaml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CustomTheme {
    /// Shown in the UI. The file name is used if there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `#RRGGBB` colors by name.
    pub palette: IndexMap<String, String>,
    /// Palette color names. Has every role.
    pub roles: BTreeMap<ThemeRole, String>,
    /// Palette color whose hue the surface containers use instead of the
    /// surface's own. Useful when the surface has no hue, like pure black.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_tint: Option<String>,
    /// Palette color names. Has every hue.
    pub base16: BTreeMap<Base16Hue, String>,
}

/// What the user wrote, before checking it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTheme {
    #[serde(default)]
    name: Option<String>,
    palette: IndexMap<String, serde_yaml::Value>,
    roles: BTreeMap<ThemeRole, String>,
    #[serde(default)]
    container_tint: Option<String>,
    #[serde(default)]
    base16: BTreeMap<Base16Hue, String>,
}

impl CustomTheme {
    /// A small neutral dark theme to build on.
    pub fn starter(name: String) -> Self {
        let yaml = include_str!("starter_theme.yaml");
        let (mut theme, _) = Self::parse(yaml).expect("the starter theme is valid");
        theme.name = Some(name);
        theme
    }

    /// The palette color `slot` uses. Only the container tint can be unset.
    pub fn slot(&self, slot: ColorSlot) -> Option<&str> {
        match slot {
            ColorSlot::Role(role) => self.roles.get(&role),
            ColorSlot::ContainerTint => self.container_tint.as_ref(),
            ColorSlot::Base16(hue) => self.base16.get(&hue),
        }
        .map(String::as_str)
    }

    /// Makes `slot` use the palette color `name`. Does nothing if there is no
    /// such color.
    pub fn set_slot(&mut self, slot: ColorSlot, name: &str) {
        let Some(name) = self.find_color(name) else {
            return;
        };
        match slot {
            ColorSlot::Role(role) => {
                self.roles.insert(role, name);
            }
            ColorSlot::ContainerTint => self.container_tint = Some(name),
            ColorSlot::Base16(hue) => {
                self.base16.insert(hue, name);
            }
        }
    }

    /// Every slot that uses the palette color `name`.
    pub fn uses(&self, name: &str) -> Vec<ColorSlot> {
        let roles = ThemeRole::all().iter().map(|role| ColorSlot::Role(*role));
        let hues = Base16Hue::all().iter().map(|hue| ColorSlot::Base16(*hue));
        roles
            .chain([ColorSlot::ContainerTint])
            .chain(hues)
            .filter(|slot| self.slot(*slot) == Some(name))
            .collect()
    }

    /// Adds a palette color and returns its name.
    pub fn add_color(&mut self, hex: &str) -> String {
        let name = (1..)
            .map(|number| match number {
                1 => "NEW_COLOR".to_string(),
                _ => format!("NEW_COLOR_{number}"),
            })
            .find(|name| self.find_color(name).is_none())
            .expect("there is always a free number");
        self.palette.insert(name.clone(), hex.to_string());
        name
    }

    /// Renames a palette color everywhere it is used, and returns its new name.
    /// `new` is written like in the UI, e.g. "Bright Red" for `BRIGHT_RED`.
    pub fn rename_color(&mut self, old: &str, new: &str) -> Result<String, RenameColorError> {
        let new = new
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("_")
            .to_uppercase();
        if new.is_empty() {
            return Err(RenameColorError::Empty);
        }
        // Keep the user's own capitalization if nothing else changed.
        if new == old.to_uppercase() {
            return Ok(old.to_string());
        }
        if self
            .palette
            .keys()
            .any(|name| name != old && name.to_uppercase() == new)
        {
            return Err(RenameColorError::Taken);
        }

        let uses = self.uses(old);
        self.palette = std::mem::take(&mut self.palette)
            .into_iter()
            .map(|(name, hex)| (if name == old { new.clone() } else { name }, hex))
            .collect();
        for slot in uses {
            self.set_slot(slot, &new);
        }
        Ok(new)
    }

    /// Removes a palette color, unless something uses it. Returns whether it was
    /// removed.
    pub fn remove_color(&mut self, name: &str) -> bool {
        self.uses(name).is_empty() && self.palette.shift_remove(name).is_some()
    }

    /// Makes role changes from the config part of the theme itself.
    pub fn apply_overrides(&mut self, overrides: &RoleOverrides) {
        for (role, name) in overrides {
            if self.find_color(name).is_none() {
                continue;
            }
            self.set_slot(ColorSlot::Role(*role), name);
            if *role == ThemeRole::Surface {
                // The tint was picked for the theme's own surface.
                self.container_tint = None;
            }
        }
    }

    /// The palette's spelling of `name`, ignoring case.
    fn find_color(&self, name: &str) -> Option<String> {
        self.palette
            .keys()
            .find(|key| key.eq_ignore_ascii_case(name))
            .cloned()
    }

    /// Reads a theme file. Only `primary`, `surface` and `on_surface` are
    /// required; other roles and hues fall back to related ones. Entries that
    /// can't be used are left out and described in the returned list.
    pub(crate) fn parse(yaml: &str) -> Result<(Self, Vec<String>), String> {
        let raw: RawTheme = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
        let mut problems = Vec::new();

        let mut palette = IndexMap::new();
        for (name, value) in raw.palette {
            match value.as_str().and_then(normalize_hex) {
                Some(hex) => {
                    palette.insert(name, hex);
                }
                None => problems.push(format!(
                    "palette color {name} isn't a color like \"#1E1E2E\" (the quotes are needed)"
                )),
            }
        }

        // Look names up ignoring case, and keep the palette's spelling.
        let mut resolve = |user: &str, name: String| {
            let found = palette.keys().find(|key| key.eq_ignore_ascii_case(&name));
            if found.is_none() {
                problems.push(format!("{user} uses {name}, which isn't in the palette"));
            }
            found.cloned()
        };

        let mut roles: BTreeMap<_, _> = raw
            .roles
            .into_iter()
            .filter_map(|(role, name)| Some((role, resolve(&format!("{role:?}"), name)?)))
            .collect();
        let container_tint = raw
            .container_tint
            .and_then(|name| resolve("container_tint", name));
        let mut base16: BTreeMap<_, _> = raw
            .base16
            .into_iter()
            .filter_map(|(hue, name)| Some((hue, resolve(&format!("{hue:?}"), name)?)))
            .collect();

        for (role, key) in [
            (ThemeRole::Primary, "primary"),
            (ThemeRole::Surface, "surface"),
            (ThemeRole::OnSurface, "on_surface"),
        ] {
            if !roles.contains_key(&role) {
                problems.push(format!("roles needs a usable {key} color"));
                return Err(problems.join("; "));
            }
        }

        // Each fallback comes after the role it copies.
        for (role, fallback) in [
            (ThemeRole::Secondary, ThemeRole::Primary),
            (ThemeRole::Tertiary, ThemeRole::Secondary),
            (ThemeRole::OnSurfaceVariant, ThemeRole::OnSurface),
            (ThemeRole::Outline, ThemeRole::OnSurfaceVariant),
            (ThemeRole::OutlineVariant, ThemeRole::Outline),
        ] {
            let color = roles[&fallback].clone();
            roles.entry(role).or_insert(color);
        }
        let error = base16
            .get(&Base16Hue::Red)
            .unwrap_or(&roles[&ThemeRole::Primary])
            .clone();
        roles.entry(ThemeRole::Error).or_insert(error);

        for (hue, fallback) in [
            (Base16Hue::Red, ThemeRole::Error),
            (Base16Hue::Orange, ThemeRole::Error),
            (Base16Hue::Yellow, ThemeRole::Tertiary),
            (Base16Hue::Green, ThemeRole::Secondary),
            (Base16Hue::Cyan, ThemeRole::Tertiary),
            (Base16Hue::Blue, ThemeRole::Primary),
            (Base16Hue::Purple, ThemeRole::Secondary),
            (Base16Hue::Brown, ThemeRole::Error),
        ] {
            base16
                .entry(hue)
                .or_insert_with(|| roles[&fallback].clone());
        }

        let theme = Self {
            name: raw
                .name
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty()),
            palette,
            roles,
            container_tint,
            base16,
        };
        Ok((theme, problems))
    }
}

/// `#RRGGBB` in upper case, or `None` if `color` isn't a six-digit hex color.
pub fn normalize_hex(color: &str) -> Option<String> {
    let digits = color.trim();
    let digits = digits.strip_prefix('#').unwrap_or(digits);
    let valid = digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    valid.then(|| format!("#{}", digits.to_ascii_uppercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r##"
name: Mine
palette:
  INK: "#101318"
  PAPER: "eaeff5"
  CORAL: "#FF7A66"
roles:
  surface: ink
  on_surface: PAPER
  primary: CORAL
"##;

    #[test]
    fn missing_roles_and_hues_fall_back() {
        let (theme, problems) = CustomTheme::parse(MINIMAL).unwrap();
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(theme.palette["PAPER"], "#EAEFF5");
        assert_eq!(theme.roles[&ThemeRole::Surface], "INK");
        assert_eq!(theme.roles[&ThemeRole::Tertiary], "CORAL");
        assert_eq!(theme.roles[&ThemeRole::OutlineVariant], "PAPER");
        assert_eq!(theme.roles.len(), ThemeRole::all().len());
        assert_eq!(theme.base16.len(), Base16Hue::all().len());
    }

    #[test]
    fn saved_themes_load_unchanged_and_keep_palette_order() {
        let (theme, _) = CustomTheme::parse(MINIMAL).unwrap();
        let yaml = serde_yaml::to_string(&theme).unwrap();
        let (loaded, problems) = CustomTheme::parse(&yaml).unwrap();
        assert!(problems.is_empty());
        assert_eq!(loaded, theme);
        assert!(loaded.palette.keys().eq(["INK", "PAPER", "CORAL"]));
    }

    #[test]
    fn unusable_entries_are_reported_but_not_fatal() {
        // Without quotes, YAML reads "#445566" as a comment.
        let yaml = MINIMAL.replace(
            "roles:",
            "  GREY: #445566\n  BAD: \"#12\"\nroles:\n  outline: NOPE",
        );
        let (theme, problems) = CustomTheme::parse(&yaml).unwrap();
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(!theme.palette.contains_key("GREY"));
        assert_eq!(theme.roles[&ThemeRole::Outline], "PAPER");
    }

    #[test]
    fn renaming_a_color_updates_its_uses_and_keeps_its_place() {
        let (mut theme, _) = CustomTheme::parse(MINIMAL).unwrap();
        theme.set_slot(ColorSlot::ContainerTint, "ink");
        assert_eq!(
            theme.rename_color("INK", " deep  blue "),
            Ok("DEEP_BLUE".into())
        );
        assert!(theme.palette.keys().eq(["DEEP_BLUE", "PAPER", "CORAL"]));
        assert_eq!(
            theme.uses("DEEP_BLUE"),
            [
                ColorSlot::Role(ThemeRole::Surface),
                ColorSlot::ContainerTint
            ]
        );

        assert_eq!(
            theme.rename_color("PAPER", "Coral"),
            Err(RenameColorError::Taken)
        );
        assert_eq!(
            theme.rename_color("PAPER", "  "),
            Err(RenameColorError::Empty)
        );
        assert_eq!(theme.rename_color("PAPER", "paper"), Ok("PAPER".into()));
    }

    #[test]
    fn only_unused_colors_can_be_removed() {
        let (mut theme, _) = CustomTheme::parse(MINIMAL).unwrap();
        assert!(!theme.remove_color("CORAL"));
        let first = theme.add_color("#808080");
        let second = theme.add_color("#808080");
        assert_ne!(first, second);
        assert!(theme.remove_color(&first));
        assert!(theme.palette.keys().eq(["INK", "PAPER", "CORAL", &second]));
    }

    #[test]
    fn overrides_become_part_of_the_theme() {
        let (mut theme, _) = CustomTheme::parse(MINIMAL).unwrap();
        theme.set_slot(ColorSlot::ContainerTint, "CORAL");
        theme.apply_overrides(&RoleOverrides::from([
            (ThemeRole::Primary, "paper".to_string()),
            (ThemeRole::Error, "NOPE".to_string()),
        ]));
        assert_eq!(theme.roles[&ThemeRole::Primary], "PAPER");
        assert_eq!(theme.roles[&ThemeRole::Error], "CORAL");
        assert!(theme.container_tint.is_some());
        theme.apply_overrides(&RoleOverrides::from([(
            ThemeRole::Surface,
            "PAPER".to_string(),
        )]));
        assert_eq!(theme.container_tint, None);
    }

    #[test]
    fn the_starter_theme_has_no_problems() {
        let (theme, problems) = CustomTheme::parse(include_str!("starter_theme.yaml")).unwrap();
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(CustomTheme::starter("Mine".into()).palette, theme.palette);
    }

    #[test]
    fn themes_without_the_required_roles_are_rejected() {
        let error = CustomTheme::parse(&MINIMAL.replace("primary: CORAL", "primary: NOPE"));
        assert!(error.unwrap_err().contains("primary"));
        assert!(CustomTheme::parse("name: Empty").is_err());
        assert!(CustomTheme::parse("").is_err());
    }
}
