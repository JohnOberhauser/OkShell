use crate::common_widgets::slide_toggle::SlideToggle;
use okshell_common::watch;
use okshell_config::schema::bars::PrivacyConfig;
use okshell_i18n::t;
use okshell_services::{PrivacyState, SensorUsage, privacy_service};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

/// An icon for each of the microphone, camera and screen that is being
/// captured. Hidden when none are.
pub(crate) struct PrivacyModel {
    config: PrivacyConfig,
    /// What the icons show. Once nothing is captured anymore this keeps the last state, so the
    /// icons are still there while the widget slides shut.
    state: PrivacyState,
    toggle: SlideToggle,
}

#[derive(Debug)]
pub(crate) enum PrivacyInput {}

#[derive(Debug)]
pub(crate) enum PrivacyOutput {}

pub(crate) struct PrivacyInit {
    pub(crate) orientation: gtk::Orientation,
    pub(crate) config: PrivacyConfig,
}

#[derive(Debug)]
pub(crate) enum PrivacyCommandOutput {
    StateChanged,
}

#[relm4::component(pub)]
impl Component for PrivacyModel {
    type CommandOutput = PrivacyCommandOutput;
    type Input = PrivacyInput;
    type Output = PrivacyOutput;
    type Init = PrivacyInit;

    view! {
        #[root]
        gtk::Revealer {
            gtk::Box {
                add_css_class: "privacy-bar-widget",
                set_orientation: params.orientation,
                set_hexpand: params.orientation == gtk::Orientation::Vertical,
                set_vexpand: params.orientation == gtk::Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                gtk::Box {
                    set_css_classes: &["ok-button-error", "ok-bar-widget"],
                    #[watch]
                    set_visible: model.microphone(),
                    #[watch]
                    set_tooltip_text: Some(&microphone_tooltip(&model.state.microphone)),

                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("microphone-sensitivity-high-symbolic"),
                    },
                },

                gtk::Box {
                    set_css_classes: &["ok-button-error", "ok-bar-widget"],
                    #[watch]
                    set_visible: model.camera(),
                    #[watch]
                    set_tooltip_text: Some(&camera_tooltip(&model.state.camera)),

                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("camera-video-symbolic"),
                    },
                },

                gtk::Box {
                    set_css_classes: &["ok-button-error", "ok-bar-widget"],
                    #[watch]
                    set_visible: model.screen(),
                    #[watch]
                    set_tooltip_text: Some(&screen_tooltip(&model.state.screen)),

                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("screenshot-monitor-symbolic"),
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let service = privacy_service();
        watch!(sender, [service.watch()], |out| {
            let _ = out.send(PrivacyCommandOutput::StateChanged);
        });

        let mut model = PrivacyModel {
            config: params.config,
            state: service.get(),
            toggle: SlideToggle::new(&root, params.orientation),
        };
        model.set_state(service.get());

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            PrivacyCommandOutput::StateChanged => self.set_state(privacy_service().get()),
        }
    }
}

impl PrivacyModel {
    fn set_state(&mut self, state: PrivacyState) {
        let shown = (self.config.microphone && state.microphone.active)
            || (self.config.camera && state.camera.active)
            || (self.config.screen && state.screen.active);
        if shown {
            self.state = state;
        }
        self.toggle.set_shown(shown);
    }

    fn microphone(&self) -> bool {
        self.config.microphone && self.state.microphone.active
    }

    fn camera(&self) -> bool {
        self.config.camera && self.state.camera.active
    }

    fn screen(&self) -> bool {
        self.config.screen && self.state.screen.active
    }
}

fn microphone_tooltip(usage: &SensorUsage) -> String {
    if usage.names.is_empty() {
        t!("privacy-tooltip-microphone")
    } else {
        t!(
            "privacy-tooltip-microphone-names",
            names = usage.names.join(", ")
        )
    }
}

fn camera_tooltip(usage: &SensorUsage) -> String {
    if usage.names.is_empty() {
        t!("privacy-tooltip-camera")
    } else {
        t!(
            "privacy-tooltip-camera-names",
            names = usage.names.join(", ")
        )
    }
}

fn screen_tooltip(usage: &SensorUsage) -> String {
    let captured = if usage.captured.is_empty() {
        t!("privacy-tooltip-screen")
    } else {
        t!(
            "privacy-tooltip-screen-names",
            names = usage.captured.join(", ")
        )
    };
    if usage.names.is_empty() {
        return captured;
    }
    let shared_with = t!(
        "privacy-tooltip-screen-shared-with",
        names = usage.names.join(", ")
    );
    format!("{captured}\n{shared_with}")
}
