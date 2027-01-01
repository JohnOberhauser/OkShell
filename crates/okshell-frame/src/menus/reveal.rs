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
use crate::menus::menu_widgets::wallpaper::wallpaper_menu_widget::{
    WallpaperMenuWidgetInput, WallpaperMenuWidgetModel,
};
use std::cell::RefCell;

use gtk4_layer_shell::{KeyboardMode, LayerShell};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use relm4::gtk::{glib, prelude::*};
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

thread_local! {
    /// The widgets that want keyboard input now, in any window.
    static KEYBOARD_REQUESTS: RefCell<Vec<(glib::WeakRef<gtk::Widget>, KeyboardMode)>> =
        const { RefCell::new(Vec::new()) };
}

/// Asks for keyboard input in the widget's window, until [`release_keyboard`].
///
/// All menus share one window, and when switching menus the new one can open before the old one
/// closes. So a widget must not set the window's mode itself: it could undo what another needs.
///
/// When opening a menu, move the focus into it before calling this. Otherwise it stays on the bar
/// button, and pressing space closes the menu again. Some entries also turn off the
/// keyboard when they lose the focus, which has to happen first.
pub(crate) fn request_keyboard(widget: &impl IsA<gtk::Widget>, mode: KeyboardMode) {
    set_request(widget.upcast_ref(), Some(mode));
}

/// Ends the widget's request. The keyboard stays on if another widget still wants it.
pub(crate) fn release_keyboard(widget: &impl IsA<gtk::Widget>) {
    set_request(widget.upcast_ref(), None);
}

/// Takes the keyboard only while one of the text fields in `widget` is being used, so that other
/// programs can still be typed in while the menu is open.
pub(crate) fn take_keyboard_for_text(widget: &impl IsA<gtk::Widget>) {
    let click = gtk::GestureClick::new();
    click.set_button(0);
    // Runs before the clicked widget handles the press. A click is the only sign that the field
    // is wanted: without the keyboard, it can already have the focus within our window.
    click.set_propagation_phase(gtk::PropagationPhase::Capture);
    click.connect_pressed(|click, _, x, y| {
        let Some(widget) = click.widget() else {
            return;
        };
        let clicked = widget.pick(x, y, gtk::PickFlags::DEFAULT);
        let is_in = |ty| clicked.as_ref().is_some_and(|c| c.ancestor(ty).is_some());
        if is_in(gtk::Text::static_type()) {
            request_keyboard(&widget, KeyboardMode::OnDemand);
        } else if !is_in(gtk::Editable::static_type()) {
            // The buttons inside a field change nothing. Anything else ends the typing.
            release_keyboard(&widget);
        }
    });
    widget.add_controller(click);

    // Also happens when another window gets the keyboard.
    let focus = gtk::EventControllerFocus::new();
    focus.connect_leave(|focus| {
        if let Some(widget) = focus.widget() {
            release_keyboard(&widget);
        }
    });
    widget.add_controller(focus);

    widget.connect_unmap(|widget| release_keyboard(widget));
}

fn set_request(widget: &gtk::Widget, mode: Option<KeyboardMode>) {
    let window = widget.toplevel_window();
    let window_mode = KEYBOARD_REQUESTS.with_borrow_mut(|requests| {
        // Also forgets widgets that no longer exist.
        requests.retain(|(w, _)| w.upgrade().is_some_and(|w| w != *widget));
        if let Some(mode) = mode {
            requests.push((widget.downgrade(), mode));
        }
        strongest_mode(
            requests
                .iter()
                .filter(|(w, _)| w.upgrade().and_then(|w| w.toplevel_window()) == window)
                .map(|(_, mode)| *mode),
        )
    });
    if let Some(window) = window {
        window.set_keyboard_mode(window_mode);
    }
}

fn strongest_mode(modes: impl Iterator<Item = KeyboardMode>) -> KeyboardMode {
    modes
        .max_by_key(|mode| match mode {
            KeyboardMode::Exclusive => 2,
            KeyboardMode::OnDemand => 1,
            _ => 0,
        })
        .unwrap_or(KeyboardMode::None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strongest_mode_wins_in_any_order() {
        use KeyboardMode::{Exclusive, None, OnDemand};

        assert_eq!(strongest_mode([].into_iter()), None);
        assert_eq!(strongest_mode([OnDemand].into_iter()), OnDemand);
        assert_eq!(strongest_mode([OnDemand, Exclusive].into_iter()), Exclusive);
        assert_eq!(strongest_mode([Exclusive, OnDemand].into_iter()), Exclusive);
    }
}
