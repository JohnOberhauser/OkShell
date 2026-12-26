use reactive_stores::{Patch, Store};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::schema::bars::Bars;
use crate::schema::general::General;
use crate::schema::idle::Idle;
use crate::schema::menus::Menus;
use crate::schema::night_light::NightLight;
use crate::schema::notifications::Notifications;
use crate::schema::removable_disks::RemovableDisks;
use crate::schema::sounds::Sounds;
use crate::schema::theme::Theme;
use crate::schema::wallpaper::Wallpaper;

#[derive(
    Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, Store, Patch, JsonSchema,
)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub theme: Theme,
    pub bars: Bars,
    pub menus: Menus,
    pub notifications: Notifications,
    pub wallpaper: Wallpaper,
    pub night_light: NightLight,
    pub idle: Idle,
    pub removable_disks: RemovableDisks,
    pub sounds: Sounds,
}
