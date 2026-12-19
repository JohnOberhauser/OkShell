use okshell_config::schema::bars::NotificationsConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct NotificationsConfigModel {
    config: NotificationsConfig,
}

#[derive(Debug)]
pub enum NotificationsConfigInput {
    ShowAlertDotChanged(bool),
}

#[derive(Debug)]
pub enum NotificationsConfigOutput {
    Changed(NotificationsConfig),
}

#[relm4::component(pub)]
impl Component for NotificationsConfigModel {
    type CommandOutput = ();
    type Input = NotificationsConfigInput;
    type Output = NotificationsConfigOutput;
    type Init = NotificationsConfig;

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
                        set_label: &t!("bar-notifications-show-alert-dot"),
                        set_halign: gtk::Align::Start,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("bar-notifications-show-alert-dot-description"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Switch {
                    set_valign: gtk::Align::Center,
                    set_active: model.config.show_alert_dot,
                    connect_active_notify[sender] => move |s| {
                        sender.input(NotificationsConfigInput::ShowAlertDotChanged(s.is_active()));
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
        let model = NotificationsConfigModel { config };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            NotificationsConfigInput::ShowAlertDotChanged(show) => {
                if self.config.show_alert_dot == show {
                    return;
                }
                self.config.show_alert_dot = show;
            }
        }
        let _ = sender.output(NotificationsConfigOutput::Changed(self.config.clone()));
    }
}
