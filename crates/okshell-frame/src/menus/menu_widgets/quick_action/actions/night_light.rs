use okshell_gamma::gamma_service;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct NightLightModel {
    enabled: bool,
}

#[derive(Debug)]
pub(crate) enum NightLightInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum NightLightOutput {}

pub(crate) struct NightLightInit {}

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
            #[name = "button"]
            gtk::Button {
                #[watch]
                set_css_classes: if model.enabled {
                    &["ok-button-surface", "ok-button-medium", "selected"]
                } else {
                    &["ok-button-surface", "ok-button-medium"]
                },
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(NightLightInput::Clicked);
                },

                #[name = "action_icon_image"]
                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("nightlight-symbolic"),
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut rx = gamma_service().subscribe();
        let enabled = rx.borrow_and_update().enabled;

        // Stops when the widget is dropped, e.g. when the menu is rebuilt.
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

        let model = NightLightModel { enabled };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NightLightInput::Clicked => {
                let gamma_service = gamma_service();
                gamma_service.set_enabled(!self.enabled);
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NightLightCommandOutput::EnabledChanged(enabled) => self.enabled = enabled,
        }

        self.update_view(widgets, sender);
    }
}
