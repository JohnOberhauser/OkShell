use std::collections::BTreeMap;

use okshell_i18n::t;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;
use crate::schema::theme::Themes;

/// The Material roles a static theme picks by hand. All other roles are derived
/// from these.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ThemeRole {
    Primary,
    Secondary,
    Tertiary,
    Error,
    Surface,
    OnSurface,
    OnSurfaceVariant,
    Outline,
    OutlineVariant,
}

impl ThemeRole {
    pub fn all() -> &'static [Self] {
        &[
            Self::Primary,
            Self::Secondary,
            Self::Tertiary,
            Self::Error,
            Self::Surface,
            Self::OnSurface,
            Self::OnSurfaceVariant,
            Self::Outline,
            Self::OutlineVariant,
        ]
    }

    pub fn label(&self) -> String {
        match self {
            Self::Primary => t!("theme-role-primary"),
            Self::Secondary => t!("theme-role-secondary"),
            Self::Tertiary => t!("theme-role-tertiary"),
            Self::Error => t!("theme-role-error"),
            Self::Surface => t!("theme-role-surface"),
            Self::OnSurface => t!("theme-role-on-surface"),
            Self::OnSurfaceVariant => t!("theme-role-on-surface-variant"),
            Self::Outline => t!("theme-role-outline"),
            Self::OutlineVariant => t!("theme-role-outline-variant"),
        }
    }

    pub fn description(&self) -> String {
        match self {
            Self::Primary => t!("theme-role-primary-description"),
            Self::Secondary => t!("theme-role-secondary-description"),
            Self::Tertiary => t!("theme-role-tertiary-description"),
            Self::Error => t!("theme-role-error-description"),
            Self::Surface => t!("theme-role-surface-description"),
            Self::OnSurface => t!("theme-role-on-surface-description"),
            Self::OnSurfaceVariant => t!("theme-role-on-surface-variant-description"),
            Self::Outline => t!("theme-role-outline-description"),
            Self::OutlineVariant => t!("theme-role-outline-variant-description"),
        }
    }
}

/// Palette color names (e.g. `SKY`) by role.
pub type RoleOverrides = BTreeMap<ThemeRole, String>;

/// Roles the user reassigned to other colors of a static theme's palette, kept
/// per theme so switching themes doesn't lose them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(transparent)]
pub struct ThemeOverrides(BTreeMap<Themes, RoleOverrides>);

impl_patch_field!(ThemeOverrides);

impl ThemeOverrides {
    pub fn for_theme(&self, theme: &Themes) -> Option<&RoleOverrides> {
        self.0.get(theme)
    }

    pub fn get(&self, theme: &Themes, role: ThemeRole) -> Option<&str> {
        self.for_theme(theme)?.get(&role).map(String::as_str)
    }

    /// Sets the palette color for `role`. `None` goes back to the default.
    pub fn set(&mut self, theme: Themes, role: ThemeRole, color: Option<String>) {
        let roles = self.0.entry(theme.clone()).or_default();
        match color {
            Some(color) => {
                roles.insert(role, color);
            }
            None => {
                roles.remove(&role);
            }
        }
        if roles.is_empty() {
            self.0.remove(&theme);
        }
    }

    /// Puts every role of `theme` back to its default.
    pub fn reset(&mut self, theme: &Themes) {
        self.0.remove(theme);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::theme::Theme;
    use figment::{
        Figment,
        providers::{Format, Serialized, Yaml},
    };

    /// Loads YAML over the defaults, like the real config.
    fn load(yaml: &str) -> Result<Theme, Box<figment::Error>> {
        Figment::from(Serialized::defaults(Theme::default()))
            .merge(Yaml::string(yaml))
            .extract()
            .map_err(Box::new)
    }

    #[test]
    fn loads_from_yaml_and_survives_saving() {
        let theme = load(
            "theme: CatppuccinMocha\noverrides:\n  CatppuccinMocha:\n    primary: SKY\n    on_surface_variant: TEAL\n",
        )
        .unwrap();
        let mocha = Themes::CatppuccinMocha;
        assert_eq!(theme.overrides.get(&mocha, ThemeRole::Primary), Some("SKY"));
        assert_eq!(
            theme.overrides.get(&mocha, ThemeRole::OnSurfaceVariant),
            Some("TEAL")
        );
        assert_eq!(theme.overrides.get(&mocha, ThemeRole::Error), None);

        let saved = serde_yaml::to_string(&theme).unwrap();
        assert_eq!(load(&saved).unwrap(), theme);
    }

    #[test]
    fn existing_configs_have_no_overrides() {
        let theme = load("theme: Dracula").unwrap();
        assert_eq!(theme.overrides, ThemeOverrides::default());
    }

    #[test]
    fn custom_themes_load_from_yaml_and_survive_saving() {
        let theme =
            load("theme: custom:my-theme\noverrides:\n  custom:my-theme:\n    primary: SKY\n")
                .unwrap();
        let Themes::Custom(id) = &theme.theme else {
            panic!("{:?}", theme.theme);
        };
        assert_eq!(id.as_str(), "my-theme");
        assert_eq!(
            theme.overrides.get(&theme.theme, ThemeRole::Primary),
            Some("SKY")
        );

        let saved = serde_yaml::to_string(&theme).unwrap();
        assert!(saved.contains("theme: custom:my-theme"), "{saved}");
        assert_eq!(load(&saved).unwrap(), theme);
    }

    #[test]
    fn misspelled_theme_names_are_rejected() {
        let error = load("theme: Draculla").unwrap_err().to_string();
        assert!(error.contains("built-in theme name"), "{error}");
        assert!(load("theme: 'custom:'").is_err());
    }

    #[test]
    fn clearing_the_last_role_removes_the_theme() {
        let mut overrides = ThemeOverrides::default();
        overrides.set(Themes::Dracula, ThemeRole::Primary, Some("PINK".into()));
        overrides.set(Themes::Dracula, ThemeRole::Primary, None);
        assert_eq!(overrides, ThemeOverrides::default());

        overrides.set(Themes::Dracula, ThemeRole::Error, Some("PINK".into()));
        overrides.reset(&Themes::Dracula);
        assert_eq!(overrides, ThemeOverrides::default());
    }
}
