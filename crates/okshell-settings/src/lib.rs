use crate::settings::{SettingsWindowInit, SettingsWindowInput, SettingsWindowModel};
use relm4::gtk::prelude::{GtkWindowExt, WidgetExt};
use relm4::{Component, ComponentController};
use std::cell::RefCell;

mod about;
mod alert_sound_settings;
mod bar_settings;
mod bluetooth_settings;
mod general_settings;
mod idle_settings;
mod menu_settings;
mod network_settings;
mod night_light_settings;
mod notification_settings;
mod power_settings;
mod profile_settings;
mod removable_disk_settings;
mod reorder_list;
mod rows;
pub mod settings;
mod settings_clamp;
mod settings_navigator;
mod sound_settings;
mod theme_settings;
mod user_settings;
mod wallpaper_settings;
mod widget_row;

pub use sound_settings::app_row::{AppRowInit, AppRowModel};

thread_local! {
    static SETTINGS_ROOT: RefCell<Option<relm4::Controller<SettingsWindowModel>>> = const { RefCell::new(None) };
}

pub fn open_settings() {
    let already_open =
        SETTINGS_ROOT.with(|w| w.borrow().as_ref().is_some_and(|c| c.widget().is_visible()));

    if already_open {
        SETTINGS_ROOT.with(|w| {
            if let Some(c) = w.borrow().as_ref() {
                c.widget().present();
            }
        });
        return;
    }

    let controller = SettingsWindowModel::builder()
        .launch(SettingsWindowInit {})
        .detach();

    SETTINGS_ROOT.with(|w| {
        *w.borrow_mut() = Some(controller);
    });
}

/// Opens the settings window on its network page.
pub fn open_network_settings() {
    open_section("network");
}

/// Opens the settings window on its Bluetooth page.
pub fn open_bluetooth_settings() {
    open_section("bluetooth");
}

/// Opens the settings window on its sound page.
pub fn open_sound_settings() {
    open_section("sound");
}

fn open_section(name: &'static str) {
    open_settings();
    SETTINGS_ROOT.with(|w| {
        if let Some(c) = w.borrow().as_ref() {
            c.emit(SettingsWindowInput::ShowSection(name));
        }
    });
}

pub fn close_settings() {
    SETTINGS_ROOT.with(|w| {
        if let Some(c) = w.borrow().as_ref() {
            c.widget().close();
        }
    });
    // Drop the controller outside the borrow to avoid the double-borrow panic
    SETTINGS_ROOT.with(|w| {
        *w.borrow_mut() = None;
    });
}
