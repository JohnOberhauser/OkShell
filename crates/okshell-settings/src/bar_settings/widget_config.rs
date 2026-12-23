//! Builds the config page for widgets that have settings. Used by any widget
//! list (bars now, menus later), so each config component is written once
//! and looks the same wherever it's opened from.

use crate::bar_settings::bar_toggle_config::{BarToggleConfigModel, BarToggleConfigOutput};
use crate::bar_settings::cava_config::{CavaConfigModel, CavaConfigOutput};
use crate::bar_settings::click_actions_config::click_actions_page;
use crate::bar_settings::hyprland_workspaces_config::{
    HyprlandWorkspacesConfigModel, HyprlandWorkspacesConfigOutput,
};
use crate::bar_settings::media_controls_config::{
    MediaControlsConfigModel, MediaControlsConfigOutput,
};
use crate::bar_settings::media_info_config::{MediaInfoConfigModel, MediaInfoConfigOutput};
use crate::bar_settings::network_usage_config::{
    NetworkUsageConfigModel, NetworkUsageConfigOutput,
};
use crate::bar_settings::notifications_config::{
    NotificationsConfigModel, NotificationsConfigOutput,
};
use crate::bar_settings::privacy_config::{PrivacyConfigModel, PrivacyConfigOutput};
use crate::bar_settings::quick_settings_config::{
    QuickSettingsConfigModel, QuickSettingsConfigOutput,
};
use crate::bar_settings::tray_config::{TrayConfigModel, TrayConfigOutput};
use crate::menu_settings::spacer::{SpacerConfigModel, SpacerConfigOutput};
use okshell_config::schema::bars::{BarWidget, ClickAction, ClickActions};
use okshell_config::schema::menus::SpacerConfig;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, Controller, Sender, gtk};
use std::any::Any;

pub(crate) struct WidgetConfigPage {
    pub widget: gtk::Widget,
    /// The config component's controller; drop it to tear the page down.
    pub keepalive: Box<dyn Any>,
}

pub(crate) fn has_config(widget: &BarWidget) -> bool {
    matches!(
        widget,
        BarWidget::AudioInput(_)
            | BarWidget::AudioOutput(_)
            | BarWidget::BarToggle(_)
            | BarWidget::Bluetooth(_)
            | BarWidget::Network(_)
            | BarWidget::AudioVisualizer(_)
            | BarWidget::HyprlandWorkspaces(_)
            | BarWidget::MediaControls(_)
            | BarWidget::MediaInfo(_)
            | BarWidget::NetworkUsage(_)
            | BarWidget::Notifications(_)
            | BarWidget::Privacy(_)
            | BarWidget::QuickSettings(_)
            | BarWidget::Spacer(_)
            | BarWidget::Tray(_)
    )
}

/// `on_change` turns the edited widget into a message for `sender`.
pub(crate) fn build_config_page<M: 'static>(
    widget: &BarWidget,
    sender: &Sender<M>,
    on_change: impl Fn(BarWidget) -> M + 'static,
) -> Option<WidgetConfigPage> {
    match widget {
        BarWidget::AudioInput(clicks) => Some(clicks_page(clicks, sender, move |c| {
            on_change(BarWidget::AudioInput(c))
        })),
        BarWidget::AudioOutput(clicks) => Some(clicks_page(clicks, sender, move |c| {
            on_change(BarWidget::AudioOutput(c))
        })),
        BarWidget::Bluetooth(clicks) => Some(clicks_page(clicks, sender, move |c| {
            on_change(BarWidget::Bluetooth(c))
        })),
        BarWidget::Network(clicks) => Some(clicks_page(clicks, sender, move |c| {
            on_change(BarWidget::Network(c))
        })),
        BarWidget::BarToggle(config) => Some(page(
            BarToggleConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    BarToggleConfigOutput::Changed(c) => on_change(BarWidget::BarToggle(c)),
                }),
        )),
        BarWidget::AudioVisualizer(config) => Some(page(
            CavaConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    CavaConfigOutput::Changed(c) => on_change(BarWidget::AudioVisualizer(c)),
                }),
        )),
        BarWidget::HyprlandWorkspaces(config) => Some(page(
            HyprlandWorkspacesConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    HyprlandWorkspacesConfigOutput::Changed(c) => {
                        on_change(BarWidget::HyprlandWorkspaces(c))
                    }
                }),
        )),
        BarWidget::MediaControls(config) => Some(page(
            MediaControlsConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    MediaControlsConfigOutput::Changed(c) => on_change(BarWidget::MediaControls(c)),
                }),
        )),
        BarWidget::MediaInfo(config) => Some(page(
            MediaInfoConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    MediaInfoConfigOutput::Changed(c) => on_change(BarWidget::MediaInfo(c)),
                }),
        )),
        BarWidget::NetworkUsage(config) => Some(page(
            NetworkUsageConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    NetworkUsageConfigOutput::Changed(c) => on_change(BarWidget::NetworkUsage(c)),
                }),
        )),
        BarWidget::Notifications(config) => Some(page(
            NotificationsConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    NotificationsConfigOutput::Changed(c) => on_change(BarWidget::Notifications(c)),
                }),
        )),
        BarWidget::Privacy(config) => Some(page(
            PrivacyConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    PrivacyConfigOutput::Changed(c) => on_change(BarWidget::Privacy(c)),
                }),
        )),
        BarWidget::QuickSettings(config) => Some(page(
            QuickSettingsConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    QuickSettingsConfigOutput::Changed(c) => on_change(BarWidget::QuickSettings(c)),
                }),
        )),
        BarWidget::Spacer(config) => Some(page(
            SpacerConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    SpacerConfigOutput::SizeChanged(size) => {
                        on_change(BarWidget::Spacer(SpacerConfig { size }))
                    }
                }),
        )),
        BarWidget::Tray(config) => Some(page(
            TrayConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    TrayConfigOutput::Changed(c) => on_change(BarWidget::Tray(c)),
                }),
        )),
        _ => None,
    }
}

fn clicks_page<A: ClickAction, M: 'static>(
    clicks: &ClickActions<A>,
    sender: &Sender<M>,
    on_change: impl Fn(ClickActions<A>) -> M + 'static,
) -> WidgetConfigPage {
    let sender = sender.clone();
    WidgetConfigPage {
        widget: click_actions_page(clicks, move |c| sender.emit(on_change(c))).upcast(),
        keepalive: Box::new(()),
    }
}

fn page<C>(controller: Controller<C>) -> WidgetConfigPage
where
    C: Component + 'static,
    C::Root: IsA<gtk::Widget>,
{
    WidgetConfigPage {
        widget: controller.widget().clone().upcast(),
        keepalive: Box::new(controller),
    }
}
