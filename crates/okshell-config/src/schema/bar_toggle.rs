use reactive_stores::{KeyMap, Patch, PatchField, Store, StorePath};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema,
)]
#[serde(default)]
pub struct BarToggleConfig {
    pub action: BarToggleAction,
    pub exclude_hidden_by_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Store, JsonSchema)]
#[serde()]
pub enum BarToggleAction {
    #[default]
    ToggleAll,
    RevealAll,
    HideAll,
    Top,
    Bottom,
    Left,
    Right,
}

impl PatchField for BarToggleAction {
    fn patch_field(
        &mut self,
        new: Self,
        path: &StorePath,
        notify: &mut dyn FnMut(&StorePath),
        _keys: Option<&KeyMap>,
    ) {
        if *self != new {
            *self = new;
            notify(path);
        }
    }
}

impl BarToggleAction {
    pub fn display_name(&self) -> &'static str {
        match self {
            BarToggleAction::ToggleAll => "Toggle all bars",
            BarToggleAction::RevealAll => "Reveal all bars",
            BarToggleAction::HideAll => "Hide all bars",
            BarToggleAction::Top => "Toggle top bar",
            BarToggleAction::Bottom => "Toggle bottom bar",
            BarToggleAction::Left => "Toggle left bar",
            BarToggleAction::Right => "Toggle right bar",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|a| a.display_name()).collect()
    }

    pub fn all() -> &'static [BarToggleAction] {
        &[
            BarToggleAction::ToggleAll,
            BarToggleAction::RevealAll,
            BarToggleAction::HideAll,
            BarToggleAction::Top,
            BarToggleAction::Bottom,
            BarToggleAction::Left,
            BarToggleAction::Right,
        ]
    }

    pub fn to_index(&self) -> u32 {
        match self {
            BarToggleAction::ToggleAll => 0,
            BarToggleAction::RevealAll => 1,
            BarToggleAction::HideAll => 2,
            BarToggleAction::Top => 3,
            BarToggleAction::Bottom => 4,
            BarToggleAction::Left => 5,
            BarToggleAction::Right => 6,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => BarToggleAction::ToggleAll,
            1 => BarToggleAction::RevealAll,
            2 => BarToggleAction::HideAll,
            3 => BarToggleAction::Top,
            4 => BarToggleAction::Bottom,
            5 => BarToggleAction::Left,
            _ => BarToggleAction::Right,
        }
    }

    /// Only the all-bars actions take the exclude-hidden-by-default option.
    pub fn affects_all_bars(&self) -> bool {
        matches!(
            self,
            BarToggleAction::ToggleAll | BarToggleAction::RevealAll | BarToggleAction::HideAll
        )
    }
}
