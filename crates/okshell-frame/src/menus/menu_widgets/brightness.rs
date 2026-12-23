use crate::common_widgets::revealer_row::revealer_row_slider::{
    RevealerRowSliderInit, RevealerRowSliderInput, RevealerRowSliderModel, RevealerRowSliderOutput,
};
use okshell_utils::brightness::{
    get_brightness_icon, primary_backlight, set_brightness_fraction, spawn_brightness_watcher,
};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

/// A slider for the screen's backlight. Hidden when there isn't one.
pub(crate) struct BrightnessModel {
    slider: Controller<RevealerRowSliderModel>,
    available: bool,
    icon_name: &'static str,
}

#[derive(Debug)]
pub(crate) enum BrightnessInput {
    SetBrightness(f64),
}

#[derive(Debug)]
pub(crate) enum BrightnessOutput {}

pub(crate) struct BrightnessInit {}

#[derive(Debug)]
pub(crate) enum BrightnessCommandOutput {
    BrightnessChanged,
}

#[relm4::component(pub)]
impl Component for BrightnessModel {
    type CommandOutput = BrightnessCommandOutput;
    type Input = BrightnessInput;
    type Output = BrightnessOutput;
    type Init = BrightnessInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "brightness-menu-widget",
            set_orientation: gtk::Orientation::Horizontal,
            set_visible: model.available,

            // Only a button to line up with the volume rows.
            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-button-medium", "ok-button-no-disabled"],
                set_hexpand: false,
                set_vexpand: false,
                set_margin_end: 10,
                set_sensitive: false,

                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_icon_name: Some(model.icon_name),
                },
            },

            model.slider.widget().clone() {},
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_brightness_watcher(&sender, || BrightnessCommandOutput::BrightnessChanged);

        let slider = RevealerRowSliderModel::builder()
            .launch(RevealerRowSliderInit {})
            .forward(sender.input_sender(), |msg| match msg {
                RevealerRowSliderOutput::ValueChanged(value) => {
                    BrightnessInput::SetBrightness(value)
                }
            });

        let mut model = BrightnessModel {
            slider,
            available: primary_backlight().is_some(),
            icon_name: "brightness-medium-symbolic",
        };
        model.sync();

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            BrightnessInput::SetBrightness(fraction) => set_brightness_fraction(fraction),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BrightnessCommandOutput::BrightnessChanged => self.sync(),
        }
    }
}

impl BrightnessModel {
    /// Shows the backlight's current brightness.
    fn sync(&mut self) {
        if let Some(device) = primary_backlight() {
            let brightness = device.percentage();
            self.icon_name = get_brightness_icon(brightness.value());
            self.slider
                .emit(RevealerRowSliderInput::SetValue(brightness.fraction()));
        }
    }
}
