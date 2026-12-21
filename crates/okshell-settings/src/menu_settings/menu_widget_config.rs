//! Opens the config page for menu widgets that have settings. Containers hold
//! their own widget list, so this recurses as deep as the config nests.

use crate::bar_settings::network_usage_config::{
    NetworkUsageConfigModel, NetworkUsageConfigOutput,
};
use crate::menu_settings::always_expanded::{
    AlwaysExpandedConfigModel, AlwaysExpandedConfigOutput,
};
use crate::menu_settings::clock_tools::{ClockToolsConfigModel, ClockToolsConfigOutput};
use crate::menu_settings::container::{
    ContainerConfigInit, ContainerConfigModel, ContainerConfigOutput,
};
use crate::menu_settings::quick_actions_list::{QuickActionListModel, QuickActionListOutput};
use crate::menu_settings::spacer::{SpacerConfigModel, SpacerConfigOutput};
use crate::settings_navigator::{PageId, SettingsNavigator};
use okshell_config::schema::menus::{
    AudioInputMenuWidgetConfig, AudioOutputMenuWidgetConfig, BluetoothMenuWidgetConfig, MenuWidget,
    NetworkMenuWidgetConfig, PowerProfilesMenuWidgetConfig, QuickActionsConfig, SpacerConfig,
};
use okshell_i18n::t;
use relm4::{Component, Sender};

pub(crate) fn has_config(widget: &MenuWidget) -> bool {
    matches!(
        widget,
        MenuWidget::Container(_)
            | MenuWidget::ClockTools(_)
            | MenuWidget::Spacer(_)
            | MenuWidget::QuickActions(_)
            | MenuWidget::Network(_)
            | MenuWidget::NetworkUsage(_)
            | MenuWidget::Bluetooth(_)
            | MenuWidget::AudioOutput(_)
            | MenuWidget::AudioInput(_)
            | MenuWidget::PowerProfiles(_)
    )
}

/// Pushes `widget`'s config page. `context` is where the widget lives (shown
/// under the page title); `on_change` turns the edited widget into a message
/// for `sender`.
pub(crate) fn open_config_page<M: 'static>(
    widget: &MenuWidget,
    navigator: &SettingsNavigator,
    context: &str,
    sender: &Sender<M>,
    on_change: impl Fn(MenuWidget) -> M + 'static,
) -> Option<PageId> {
    let display_name = widget.display_name();
    let title = display_name.as_str();
    let subtitle = Some(context);

    let id = match widget {
        MenuWidget::Spacer(config) => navigator.push_controller(
            title,
            subtitle,
            SpacerConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    SpacerConfigOutput::SizeChanged(size) => {
                        on_change(MenuWidget::Spacer(SpacerConfig { size }))
                    }
                }),
        ),
        MenuWidget::ClockTools(config) => navigator.push_controller(
            title,
            subtitle,
            ClockToolsConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    ClockToolsConfigOutput::Changed(c) => on_change(MenuWidget::ClockTools(c)),
                }),
        ),
        MenuWidget::Container(config) => navigator.push_controller(
            title,
            subtitle,
            ContainerConfigModel::builder()
                .launch(ContainerConfigInit {
                    config: config.clone(),
                    navigator: navigator.clone(),
                    context: t!("common-breadcrumb", parent = context, child = title),
                })
                .forward(sender, move |output| match output {
                    ContainerConfigOutput::Changed(c) => on_change(MenuWidget::Container(c)),
                }),
        ),
        MenuWidget::QuickActions(config) => navigator.push_controller(
            title,
            subtitle,
            QuickActionListModel::builder()
                .launch(config.widgets.clone())
                .forward(sender, move |output| match output {
                    QuickActionListOutput::Changed(widgets) => {
                        on_change(MenuWidget::QuickActions(QuickActionsConfig { widgets }))
                    }
                }),
        ),
        MenuWidget::Network(config) => navigator.push_controller(
            title,
            subtitle,
            AlwaysExpandedConfigModel::builder()
                .launch(config.always_expanded)
                .forward(sender, move |output| match output {
                    AlwaysExpandedConfigOutput::Changed(always_expanded) => {
                        on_change(MenuWidget::Network(NetworkMenuWidgetConfig {
                            always_expanded,
                        }))
                    }
                }),
        ),
        MenuWidget::Bluetooth(config) => navigator.push_controller(
            title,
            subtitle,
            AlwaysExpandedConfigModel::builder()
                .launch(config.always_expanded)
                .forward(sender, move |output| match output {
                    AlwaysExpandedConfigOutput::Changed(always_expanded) => {
                        on_change(MenuWidget::Bluetooth(BluetoothMenuWidgetConfig {
                            always_expanded,
                        }))
                    }
                }),
        ),
        MenuWidget::AudioOutput(config) => navigator.push_controller(
            title,
            subtitle,
            AlwaysExpandedConfigModel::builder()
                .launch(config.always_expanded)
                .forward(sender, move |output| match output {
                    AlwaysExpandedConfigOutput::Changed(always_expanded) => {
                        on_change(MenuWidget::AudioOutput(AudioOutputMenuWidgetConfig {
                            always_expanded,
                        }))
                    }
                }),
        ),
        MenuWidget::AudioInput(config) => navigator.push_controller(
            title,
            subtitle,
            AlwaysExpandedConfigModel::builder()
                .launch(config.always_expanded)
                .forward(sender, move |output| match output {
                    AlwaysExpandedConfigOutput::Changed(always_expanded) => {
                        on_change(MenuWidget::AudioInput(AudioInputMenuWidgetConfig {
                            always_expanded,
                        }))
                    }
                }),
        ),
        MenuWidget::PowerProfiles(config) => navigator.push_controller(
            title,
            subtitle,
            AlwaysExpandedConfigModel::builder()
                .launch(config.always_expanded)
                .forward(sender, move |output| match output {
                    AlwaysExpandedConfigOutput::Changed(always_expanded) => {
                        on_change(MenuWidget::PowerProfiles(PowerProfilesMenuWidgetConfig {
                            always_expanded,
                        }))
                    }
                }),
        ),
        MenuWidget::NetworkUsage(config) => navigator.push_controller(
            title,
            subtitle,
            NetworkUsageConfigModel::builder()
                .launch(config.clone())
                .forward(sender, move |output| match output {
                    NetworkUsageConfigOutput::Changed(c) => on_change(MenuWidget::NetworkUsage(c)),
                }),
        ),
        _ => return None,
    };
    Some(id)
}
