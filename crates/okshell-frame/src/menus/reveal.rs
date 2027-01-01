use crate::menus::menu_widgets::app_launcher::app_launcher::{AppLauncherInput, AppLauncherModel};
use crate::menus::menu_widgets::audio_in::audio_in_menu_widget::{
    AudioInMenuWidgetInput, AudioInMenuWidgetModel,
};
use crate::menus::menu_widgets::audio_out::audio_out_menu_widget::{
    AudioOutMenuWidgetInput, AudioOutMenuWidgetModel,
};
use crate::menus::menu_widgets::bluetooth::bluetooth_menu_widget::{
    BluetoothMenuWidgetInput, BluetoothMenuWidgetModel,
};
use crate::menus::menu_widgets::clipboard::clipboard::{ClipboardInput, ClipboardModel};
use crate::menus::menu_widgets::clock_tools::clock_tools::{ClockToolsInput, ClockToolsModel};
use crate::menus::menu_widgets::container::{ContainerInput, ContainerModel};
use crate::menus::menu_widgets::network::network_menu_widget::{
    NetworkMenuWidgetInput, NetworkMenuWidgetModel,
};
use crate::menus::menu_widgets::notifications::notifications::{
    NotificationsInput, NotificationsModel,
};
use crate::menus::menu_widgets::power_profile::power_profile_menu_widget::{
    PowerProfileMenuWidgetInput, PowerProfileMenuWidgetModel,
};
use crate::menus::menu_widgets::screenshare::screenshare_menu_widget::{
    ScreenshareMenuWidgetInput, ScreenshareMenuWidgetModel,
};
use crate::menus::menu_widgets::screenshot::screenshot_menu_widget::{
    ScreenshotMenuWidgetInput, ScreenshotMenuWidgetModel,
};
use crate::menus::menu_widgets::sysinfo::processes::{ProcessesInput, ProcessesModel};
use crate::menus::menu_widgets::wallpaper::wallpaper_menu_widget::{
    WallpaperMenuWidgetInput, WallpaperMenuWidgetModel,
};
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use relm4::{ComponentController, Controller, RelmWidgetExt, gtk};

/// Tell every widget that cares that its menu was revealed or hidden.
///
/// Containers pass the message on to their own children, so widgets nested in
/// containers (at any depth) are notified too.
pub(crate) fn notify_reveal(controllers: &[Box<dyn GenericWidgetController>], visible: bool) {
    for controller in controllers {
        notify_one(controller.as_ref(), visible);
    }
}

fn notify_one(controller: &(dyn GenericWidgetController + 'static), visible: bool) {
    macro_rules! forward {
        ($model:ty, $input:path) => {
            if let Some(c) = controller.downcast_ref::<Controller<$model>>() {
                c.sender().send($input(visible)).ok();
                return;
            }
        };
    }

    forward!(ContainerModel, ContainerInput::ParentRevealChanged);
    forward!(AppLauncherModel, AppLauncherInput::ParentRevealChanged);
    forward!(
        NetworkMenuWidgetModel,
        NetworkMenuWidgetInput::ParentRevealChanged
    );
    forward!(
        BluetoothMenuWidgetModel,
        BluetoothMenuWidgetInput::ParentRevealChanged
    );
    forward!(
        AudioOutMenuWidgetModel,
        AudioOutMenuWidgetInput::ParentRevealChanged
    );
    forward!(
        AudioInMenuWidgetModel,
        AudioInMenuWidgetInput::ParentRevealChanged
    );
    forward!(ClockToolsModel, ClockToolsInput::ParentRevealChanged);
    forward!(ClipboardModel, ClipboardInput::ParentRevealChanged);
    forward!(NotificationsModel, NotificationsInput::ParentRevealChanged);
    forward!(
        PowerProfileMenuWidgetModel,
        PowerProfileMenuWidgetInput::ParentRevealChanged
    );
    forward!(ProcessesModel, ProcessesInput::ParentRevealChanged);
    forward!(
        ScreenshotMenuWidgetModel,
        ScreenshotMenuWidgetInput::ParentRevealChanged
    );
    forward!(
        ScreenshareMenuWidgetModel,
        ScreenshareMenuWidgetInput::ParentRevealChanged
    );
    forward!(
        WallpaperMenuWidgetModel,
        WallpaperMenuWidgetInput::ParentRevealChanged
    );
}

/// Lets a widget's text fields be typed into while its menu is open. Leaves the mode alone
/// when another widget in the same menu has asked for something else.
pub(crate) fn set_keyboard_input(widget: &gtk::Box, enabled: bool) {
    let Some(window) = widget.toplevel_window() else {
        return;
    };
    match (enabled, window.keyboard_mode()) {
        (true, KeyboardMode::None) => window.set_keyboard_mode(KeyboardMode::OnDemand),
        (false, KeyboardMode::OnDemand) => window.set_keyboard_mode(KeyboardMode::None),
        _ => {}
    }
}
