use okshell_config::schema::bar_widgets::QuickSettingsConfig;
use okshell_config::schema::quick_settings_icon::QuickSettingsIcon;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct QuickSettingsConfigModel {
    config: QuickSettingsConfig,
}

#[derive(Debug)]
pub enum QuickSettingsConfigInput {
    IconChanged(QuickSettingsIcon),
}

#[derive(Debug)]
pub enum QuickSettingsConfigOutput {
    Changed(QuickSettingsConfig),
}

#[relm4::component(pub)]
impl Component for QuickSettingsConfigModel {
    type CommandOutput = ();
    type Input = QuickSettingsConfigInput;
    type Output = QuickSettingsConfigOutput;
    type Init = QuickSettingsConfig;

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
                        set_label: "Icon",
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: "Shown on the quick settings button in the bar.",
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::DropDown::from_strings(&QuickSettingsIcon::display_names()) {
                    set_width_request: 200,
                    set_valign: gtk::Align::Center,
                    set_selected: model.config.icon.to_index(),
                    connect_selected_notify[sender] => move |d| {
                        let icon = QuickSettingsIcon::from_index(d.selected());
                        sender.input(QuickSettingsConfigInput::IconChanged(icon));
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
        let model = QuickSettingsConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            QuickSettingsConfigInput::IconChanged(icon) => {
                if self.config.icon == icon {
                    return;
                }
                self.config.icon = icon;
            }
        }
        let _ = sender.output(QuickSettingsConfigOutput::Changed(self.config.clone()));
    }
}
