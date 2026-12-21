use okshell_config::schema::bars::NetworkUsageConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct NetworkUsageConfigModel {
    config: NetworkUsageConfig,
}

#[derive(Debug)]
pub enum NetworkUsageConfigInput {
    MaxSpeedChanged(u32),
}

#[derive(Debug)]
pub enum NetworkUsageConfigOutput {
    Changed(NetworkUsageConfig),
}

#[relm4::component(pub)]
impl Component for NetworkUsageConfigModel {
    type CommandOutput = ();
    type Input = NetworkUsageConfigInput;
    type Output = NetworkUsageConfigOutput;
    type Init = NetworkUsageConfig;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-group",
            set_orientation: gtk::Orientation::Vertical,

            gtk::Box {
                add_css_class: "settings-row",
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        set_label: &t!("bar-network-usage-max-speed"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-network-usage-max-speed-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::SpinButton {
                    set_valign: gtk::Align::Center,
                    set_range: (1.0, 100000.0),
                    set_increments: (10.0, 100.0),
                    set_value: model.config.max_speed_mbps as f64,
                    connect_value_changed[sender] => move |s| {
                        sender.input(NetworkUsageConfigInput::MaxSpeedChanged(s.value() as u32));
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
        let model = NetworkUsageConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            NetworkUsageConfigInput::MaxSpeedChanged(speed) => {
                if self.config.max_speed_mbps == speed {
                    return;
                }
                self.config.max_speed_mbps = speed;
            }
        }
        let _ = sender.output(NetworkUsageConfigOutput::Changed(self.config.clone()));
    }
}
