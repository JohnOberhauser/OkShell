use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::common::impl_patch_field;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema)]
#[serde(default)]
pub struct QuickSettingsConfig {
    pub icon: QuickSettingsIcon,
}

impl Default for QuickSettingsConfig {
    fn default() -> Self {
        Self {
            icon: QuickSettingsIcon::Arch,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Store, JsonSchema)]
#[serde()]
pub enum QuickSettingsIcon {
    #[default]
    Arch,
    Nix,
    Fedora,
    Hyprland,
    Niri,
    Umbriel,
    Sway,
}

impl_patch_field!(QuickSettingsIcon);

impl QuickSettingsIcon {
    pub fn display_name(&self) -> &'static str {
        match self {
            QuickSettingsIcon::Arch => "Arch",
            QuickSettingsIcon::Fedora => "Fedora",
            QuickSettingsIcon::Hyprland => "Hyprland",
            QuickSettingsIcon::Niri => "Niri",
            QuickSettingsIcon::Nix => "Nix",
            QuickSettingsIcon::Sway => "Sway",
            QuickSettingsIcon::Umbriel => "Umbriel",
        }
    }

    pub fn display_names() -> Vec<&'static str> {
        Self::all().iter().map(|p| p.display_name()).collect()
    }

    pub fn all() -> &'static [QuickSettingsIcon] {
        &[
            QuickSettingsIcon::Arch,
            QuickSettingsIcon::Fedora,
            QuickSettingsIcon::Hyprland,
            QuickSettingsIcon::Niri,
            QuickSettingsIcon::Nix,
            QuickSettingsIcon::Sway,
            QuickSettingsIcon::Umbriel,
        ]
    }

    pub fn to_index(&self) -> u32 {
        match self {
            QuickSettingsIcon::Arch => 0,
            QuickSettingsIcon::Fedora => 1,
            QuickSettingsIcon::Hyprland => 2,
            QuickSettingsIcon::Niri => 3,
            QuickSettingsIcon::Nix => 4,
            QuickSettingsIcon::Sway => 5,
            QuickSettingsIcon::Umbriel => 6,
        }
    }

    pub fn from_index(idx: u32) -> Self {
        match idx {
            0 => QuickSettingsIcon::Arch,
            1 => QuickSettingsIcon::Fedora,
            2 => QuickSettingsIcon::Hyprland,
            3 => QuickSettingsIcon::Niri,
            5 => QuickSettingsIcon::Sway,
            6 => QuickSettingsIcon::Umbriel,
            _ => QuickSettingsIcon::Nix,
        }
    }
}
