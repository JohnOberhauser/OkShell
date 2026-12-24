//! Controls that can be updated from outside without that counting as a
//! change by the user.

use okshell_i18n::t;
use okshell_services::audio_devices::AudioDirection;
use relm4::gtk;
use relm4::gtk::glib::SignalHandlerId;
use relm4::gtk::prelude::*;
use std::fmt::Display;
use std::future::Future;
use tracing::error;

/// A dropdown whose options change at runtime.
pub(crate) struct Choice {
    pub widget: gtk::DropDown,
    options: Vec<String>,
    handler: SignalHandlerId,
}

impl Choice {
    /// `on_select` gets the position of the chosen option.
    pub fn new(on_select: impl Fn(usize) + 'static) -> Self {
        let widget = gtk::DropDown::from_strings(&[]);
        widget.set_width_request(240);
        widget.set_valign(gtk::Align::Center);
        // Device names can be long: cut them off in the button only.
        widget.set_factory(Some(&label_factory(Some(28))));
        widget.set_list_factory(Some(&label_factory(None)));
        let handler = widget.connect_selected_notify(move |dropdown| {
            if dropdown.selected() != gtk::INVALID_LIST_POSITION {
                on_select(dropdown.selected() as usize);
            }
        });
        Self {
            widget,
            options: Vec::new(),
            handler,
        }
    }

    pub fn set(&mut self, options: Vec<String>, selected: Option<usize>) {
        self.widget.block_signal(&self.handler);
        if options != self.options {
            let labels: Vec<&str> = options.iter().map(String::as_str).collect();
            self.widget.set_model(Some(&gtk::StringList::new(&labels)));
            self.options = options;
        }
        let selected = selected.map_or(gtk::INVALID_LIST_POSITION, |i| i as u32);
        if self.widget.selected() != selected {
            self.widget.set_selected(selected);
        }
        self.widget.unblock_signal(&self.handler);
    }
}

fn label_factory(max_width: Option<i32>) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(move |_, item| {
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        if let Some(max_width) = max_width {
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_max_width_chars(max_width);
        }
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            item.set_child(Some(&label));
        }
    });
    factory.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let text = item.item().and_downcast::<gtk::StringObject>();
        let label = item.child().and_downcast::<gtk::Label>();
        if let (Some(text), Some(label)) = (text, label) {
            label.set_label(&text.string());
        }
    });
    factory
}

pub(super) struct Slider {
    pub widget: gtk::Scale,
    handler: SignalHandlerId,
}

impl Slider {
    pub fn new(min: f64, max: f64, on_change: impl Fn(f64) + 'static) -> Self {
        let widget = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, 0.05);
        widget.set_css_classes(&["ok-progress-bar", "with-handle"]);
        widget.set_width_request(240);
        widget.set_valign(gtk::Align::Center);
        // `with_range` rounds to the step otherwise.
        widget.set_round_digits(-1);
        let handler = widget.connect_value_changed(move |scale| on_change(scale.value()));
        Self { widget, handler }
    }

    pub fn set(&self, value: f64) {
        self.widget.block_signal(&self.handler);
        self.widget.set_value(value);
        self.widget.unblock_signal(&self.handler);
    }
}

/// A mute button with a volume slider next to it.
pub(super) struct VolumeControl {
    pub widget: gtk::Box,
    mute: gtk::Button,
    slider: Slider,
    direction: AudioDirection,
}

impl VolumeControl {
    pub fn new(
        direction: AudioDirection,
        on_mute: impl Fn() + 'static,
        on_change: impl Fn(f64) + 'static,
    ) -> Self {
        let mute = gtk::Button::from_icon_name(volume_icon(direction, 1.0, false));
        mute.add_css_class("ok-button-surface-container-low");
        mute.set_valign(gtk::Align::Center);
        mute.connect_clicked(move |_| on_mute());

        let slider = Slider::new(0.0, 1.0, on_change);
        slider.widget.set_hexpand(true);

        let widget = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        widget.append(&mute);
        widget.append(&slider.widget);
        Self {
            widget,
            mute,
            slider,
            direction,
        }
    }

    /// Looks and acts like the menu's other sliders.
    pub fn fit_to_menu(&self) {
        self.mute.set_css_classes(&["ok-button-surface"]);
        let slider = &self.slider.widget;
        slider.remove_css_class("with-handle");
        slider.set_can_focus(false);
        slider.set_focus_on_click(false);
        slider.set_margin_end(20);
    }

    pub fn set(&self, level: f64, muted: bool) {
        self.mute
            .set_icon_name(volume_icon(self.direction, level, muted));
        self.mute.set_tooltip_text(Some(&if muted {
            t!("sound-settings-unmute")
        } else {
            t!("sound-settings-mute")
        }));
        self.slider.set(level);
    }
}

fn volume_icon(direction: AudioDirection, level: f64, muted: bool) -> &'static str {
    let percentage = (level * 100.0).round() as u16;
    let step = match percentage {
        _ if muted => 0,
        0 => 0,
        1..=33 => 1,
        34..=66 => 2,
        _ => 3,
    };
    match direction {
        AudioDirection::Output => [
            "audio-volume-muted-symbolic",
            "audio-volume-low-symbolic",
            "audio-volume-medium-symbolic",
            "audio-volume-high-symbolic",
        ][step],
        AudioDirection::Input => [
            "microphone-sensitivity-muted-symbolic",
            "microphone-sensitivity-low-symbolic",
            "microphone-sensitivity-medium-symbolic",
            "microphone-sensitivity-high-symbolic",
        ][step],
    }
}

/// Applies a change, then calls `on_error` if it didn't work.
///
/// On the main thread, so changes from dragging a slider stay in order.
pub(super) fn apply<E: Display>(
    change: impl Future<Output = Result<(), E>> + 'static,
    on_error: impl FnOnce() + 'static,
) {
    gtk::glib::spawn_future_local(async move {
        if let Err(e) = change.await {
            error!(error = %e, "cannot change sound settings");
            on_error();
        }
    });
}
