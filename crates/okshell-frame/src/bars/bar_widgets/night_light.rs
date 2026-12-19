use okshell_gamma::gamma_service;
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

/// Toggles the night light. The icon turns primary while it's on.
#[derive(Debug, Clone)]
pub(crate) struct NightLightModel {
    orientation: Orientation,
    enabled: bool,
}

#[derive(Debug)]
pub(crate) enum NightLightInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum NightLightOutput {}

pub(crate) struct NightLightInit {
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum NightLightCommandOutput {
    EnabledChanged(bool),
}

#[relm4::component(pub)]
impl Component for NightLightModel {
    type CommandOutput = NightLightCommandOutput;
    type Input = NightLightInput;
    type Output = NightLightOutput;
    type Init = NightLightInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "night-light-bar-widget",
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(NightLightInput::Clicked);
                },

                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("nightlight-symbolic"),
                    #[watch]
                    set_css_classes: if model.enabled { &["enabled"] } else { &[] },
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut rx = gamma_service().subscribe();
        let enabled = rx.borrow_and_update().enabled;

        // Stops when the widget is dropped, e.g. when the bar is rebuilt.
        sender.command(|out, shutdown| {
            shutdown
                .register(async move {
                    while rx.changed().await.is_ok() {
                        let enabled = rx.borrow_and_update().enabled;
                        if out
                            .send(NightLightCommandOutput::EnabledChanged(enabled))
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });

        let model = NightLightModel {
            orientation: params.orientation,
            enabled,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            NightLightInput::Clicked => gamma_service().set_enabled(!self.enabled),
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NightLightCommandOutput::EnabledChanged(enabled) => self.enabled = enabled,
        }
    }
}
