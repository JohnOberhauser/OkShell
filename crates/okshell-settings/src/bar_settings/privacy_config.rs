use okshell_config::schema::bars::PrivacyConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct PrivacyConfigModel {
    config: PrivacyConfig,
}

#[derive(Debug)]
pub enum PrivacyConfigInput {
    MicrophoneChanged(bool),
    CameraChanged(bool),
    ScreenChanged(bool),
}

#[derive(Debug)]
pub enum PrivacyConfigOutput {
    Changed(PrivacyConfig),
}

#[relm4::component(pub)]
impl Component for PrivacyConfigModel {
    type CommandOutput = ();
    type Input = PrivacyConfigInput;
    type Output = PrivacyConfigOutput;
    type Init = PrivacyConfig;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-group",
            set_orientation: gtk::Orientation::Vertical,

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("bar-privacy-microphone"),
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.microphone,
                    connect_active_notify[sender] => move |s| {
                        sender.input(PrivacyConfigInput::MicrophoneChanged(s.is_active()));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("bar-privacy-camera"),
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.camera,
                    connect_active_notify[sender] => move |s| {
                        sender.input(PrivacyConfigInput::CameraChanged(s.is_active()));
                    },
                },
            },

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Label {
                    set_css_classes: &["label-medium", "settings-row-title"],
                    set_label: &t!("bar-privacy-screen"),
                    set_halign: gtk::Align::Start,
                    set_hexpand: true,
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.screen,
                    connect_active_notify[sender] => move |s| {
                        sender.input(PrivacyConfigInput::ScreenChanged(s.is_active()));
                    },
                },
            },
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = PrivacyConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            PrivacyConfigInput::MicrophoneChanged(show) => self.config.microphone = show,
            PrivacyConfigInput::CameraChanged(show) => self.config.camera = show,
            PrivacyConfigInput::ScreenChanged(show) => self.config.screen = show,
        }
        let _ = sender.output(PrivacyConfigOutput::Changed(self.config.clone()));
    }
}
