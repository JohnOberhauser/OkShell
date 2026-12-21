//! Reading and changing the custom theme that the editor pages show.

use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{CustomTheme, CustomThemeId, ThemeStoreFields, Themes};
use okshell_i18n::t;
use okshell_matugen::theme_definition::PaletteColor;
use reactive_graph::prelude::{Get, GetUntracked};
use tracing::error;

/// The theme as it looks now, including role changes stored in the config.
/// Effects calling this rerun when it changes.
pub(super) fn editable_theme(id: &CustomThemeId) -> Option<CustomTheme> {
    let key = Themes::Custom(id.clone());
    let overrides = config_manager().config().theme().overrides().get();
    let mut theme = custom_themes().track(&key)?;
    if let Some(overrides) = overrides.for_theme(&key) {
        theme.apply_overrides(overrides);
    }
    Some(theme)
}

/// Changes the theme's file. Role changes stored in the config move into the file
/// too, since they would hide later edits. The error is ready to show.
pub(super) fn edit_theme(
    id: &CustomThemeId,
    change: impl FnOnce(&mut CustomTheme),
) -> Result<(), String> {
    let key = Themes::Custom(id.clone());
    let overrides = config_manager()
        .config()
        .theme()
        .overrides()
        .get_untracked()
        .for_theme(&key)
        .cloned();

    custom_themes()
        .update(id, |theme| {
            if let Some(overrides) = &overrides {
                theme.apply_overrides(overrides);
            }
            change(theme);
        })
        .map_err(|e| {
            error!("failed to save {id}: {e}");
            t!("theme-editor-save-failed", error = e.to_string())
        })?;

    if overrides.is_some() {
        config_manager().update_config(|config| config.theme.overrides.reset(&key));
    }
    Ok(())
}

/// The palette color called `name`, exactly as the palette spells it.
pub(super) fn palette_color(theme: &CustomTheme, name: &str) -> Option<PaletteColor> {
    theme.palette.get(name).map(|hex| PaletteColor {
        name: name.to_string(),
        hex: hex.clone(),
    })
}

pub(super) fn palette(theme: &CustomTheme) -> impl Iterator<Item = PaletteColor> {
    theme.palette.iter().map(|(name, hex)| PaletteColor {
        name: name.clone(),
        hex: hex.clone(),
    })
}
