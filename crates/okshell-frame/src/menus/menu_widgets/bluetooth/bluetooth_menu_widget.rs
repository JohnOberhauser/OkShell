use crate::common_widgets::hyprland_focus;
use crate::common_widgets::revealer_row::revealer_row::{
    RevealerRowInit, RevealerRowInput, RevealerRowModel, RevealerRowOutput,
};
use crate::common_widgets::revealer_row::revealer_row_label::{
    RevealerRowLabelInit, RevealerRowLabelModel,
};
use crate::menus::menu_widgets::bluetooth::bluetooth_revealed_content::{
    BluetoothRevealedContentInit, BluetoothRevealedContentInput, BluetoothRevealedContentModel,
    BluetoothRevealedContentOutput,
};
use crate::menus::menu_widgets::bluetooth::discovery::{
    acquire_discovery, release_discovery, restart_discovery,
};
use okshell_config::schema::menus::BluetoothMenuWidgetConfig;
use okshell_i18n::t;
use okshell_services::bluetooth_service;
use okshell_utils::bluetooth::{
    set_bluetooth_icon, set_bluetooth_label, spawn_bluetooth_enabled_watcher,
};
use okshell_utils::shell_apps::SETTINGS_CLASS;
use relm4::gtk::prelude::WidgetExt;
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, Sender, gtk,
};

pub(crate) struct BluetoothMenuWidgetModel {
    always_expanded: bool,
    /// This widget holds a discovery acquire that it must release.
    discovering: bool,
    /// Last seen adapter power, to spot it turning on.
    enabled: bool,
    revealer_row:
        Controller<RevealerRowModel<RevealerRowLabelModel, BluetoothRevealedContentModel>>,
}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetInput {
    RevealerRowRevealed,
    RevealerRowHidden,
    ActionButtonClicked,
    OpenSettingsClicked,
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct BluetoothMenuWidgetInit {
    pub config: BluetoothMenuWidgetConfig,
}

#[derive(Debug)]
pub(crate) enum BluetoothMenuWidgetCommandOutput {
    BluetoothStateChanged,
}

#[relm4::component(pub)]
impl Component for BluetoothMenuWidgetModel {
    type CommandOutput = BluetoothMenuWidgetCommandOutput;
    type Input = BluetoothMenuWidgetInput;
    type Output = BluetoothMenuWidgetOutput;
    type Init = BluetoothMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "audio-out-menu-widget",

            model.revealer_row.widget().clone() {}
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_bluetooth_enabled_watcher(&sender, || {
            BluetoothMenuWidgetCommandOutput::BluetoothStateChanged
        });

        let row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: t!("bluetooth-disabled"),
            })
            .detach();

        let bluetooth_revealed_content = BluetoothRevealedContentModel::builder()
            .launch(BluetoothRevealedContentInit {})
            .forward(sender.input_sender(), |msg| match msg {
                BluetoothRevealedContentOutput::OpenSettings => {
                    BluetoothMenuWidgetInput::OpenSettingsClicked
                }
            });

        let revealer_row =
            RevealerRowModel::<RevealerRowLabelModel, BluetoothRevealedContentModel>::builder()
                .launch(RevealerRowInit {
                    icon_name: "bluetooth-hardware-disabled-symbolic".into(),
                    action_button_sensitive: false,
                    always_revealed: params.config.always_expanded,
                    content: row_content,
                    revealed_content: bluetooth_revealed_content,
                })
                .forward(sender.input_sender(), |msg| match msg {
                    RevealerRowOutput::ActionButtonClicked => {
                        BluetoothMenuWidgetInput::ActionButtonClicked
                    }
                    RevealerRowOutput::Revealed => BluetoothMenuWidgetInput::RevealerRowRevealed,
                    RevealerRowOutput::Hidden => BluetoothMenuWidgetInput::RevealerRowHidden,
                });

        let model = BluetoothMenuWidgetModel {
            always_expanded: params.config.always_expanded,
            discovering: false,
            enabled: false,
            revealer_row,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BluetoothMenuWidgetInput::RevealerRowRevealed => {
                if !self.discovering {
                    self.discovering = true;
                    acquire_discovery();
                }
                self.revealer_row
                    .model()
                    .revealed_content
                    .emit(BluetoothRevealedContentInput::Revealed);
            }
            BluetoothMenuWidgetInput::RevealerRowHidden => {
                if self.discovering {
                    self.discovering = false;
                    release_discovery();
                }
                self.revealer_row
                    .model()
                    .revealed_content
                    .emit(BluetoothRevealedContentInput::Hidden);
            }
            BluetoothMenuWidgetInput::ParentRevealChanged(revealed) => {
                if !revealed {
                    self.revealer_row.emit(RevealerRowInput::SetRevealed(false));
                } else if self.always_expanded {
                    // Always-expanded rows start discovery when the menu opens.
                    self.revealer_row.emit(RevealerRowInput::SetRevealed(true));
                }
            }
            BluetoothMenuWidgetInput::OpenSettingsClicked => {
                let _ = sender.output(BluetoothMenuWidgetOutput::CloseMenu);
                okshell_settings::open_bluetooth_settings();
                // If it was already open, it may be on another workspace.
                hyprland_focus::focus_class(SETTINGS_CLASS);
            }
            BluetoothMenuWidgetInput::ActionButtonClicked => {
                let bluetooth = bluetooth_service();
                if !bluetooth.available.get() {
                    return;
                }
                let enable = !bluetooth.enabled.get();
                tokio::spawn(async move {
                    let _ = if enable {
                        bluetooth.enable().await
                    } else {
                        bluetooth.disable().await
                    };
                });
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            BluetoothMenuWidgetCommandOutput::BluetoothStateChanged => {
                set_bluetooth_icon(&self.revealer_row.widgets().action_icon_image);
                set_bluetooth_label(&self.revealer_row.model().content.widgets().label);

                let bluetooth = bluetooth_service();
                self.revealer_row
                    .emit(RevealerRowInput::SetActionButtonSensitive(
                        bluetooth.available.get(),
                    ));

                let enabled = bluetooth.enabled.get();
                if enabled && !self.enabled && self.discovering {
                    restart_discovery();
                }
                self.enabled = enabled;
            }
        }
    }

    fn shutdown(&mut self, _widgets: &mut Self::Widgets, _output: Sender<Self::Output>) {
        // Removed or rebuilt while open: give back our hold on discovery.
        if self.discovering {
            self.discovering = false;
            release_discovery();
        }
    }
}
