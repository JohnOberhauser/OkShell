use std::collections::BTreeMap;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::schema::theme::ThemeRole;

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
fn normalize_hex(color: &str) -> Option<String> {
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
    fn themes_without_the_required_roles_are_rejected() {
        let error = CustomTheme::parse(&MINIMAL.replace("primary: CORAL", "primary: NOPE"));
        assert!(error.unwrap_err().contains("primary"));
        assert!(CustomTheme::parse("name: Empty").is_err());
        assert!(CustomTheme::parse("").is_err());
    }
}
