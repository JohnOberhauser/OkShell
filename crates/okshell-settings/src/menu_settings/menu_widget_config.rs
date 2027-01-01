//! Opens the config page for menu widgets that have settings. Containers hold
//! their own widget list, so this recurses as deep as the config nests.

use crate::menu_settings::always_expanded::{
    AlwaysExpandedConfigModel, AlwaysExpandedConfigOutput,
};
use crate::menu_settings::clock_tools::{ClockToolsConfigModel, ClockToolsConfigOutput};
use crate::menu_settings::container::{
    ContainerConfigInit, ContainerConfigModel, ContainerConfigOutput,
};
use crate::menu_settings::list_height::{ListHeightConfigModel, ListHeightConfigOutput};
use crate::menu_settings::quick_actions_list::{QuickActionListModel, QuickActionListOutput};
use crate::menu_settings::spacer::{SpacerConfigModel, SpacerConfigOutput};
use crate::menu_settings::usage::{UsageConfigInit, UsageConfigModel, UsageConfigOutput};
use crate::settings_navigator::{PageId, SettingsNavigator};
use okshell_config::schema::menus::{
    AudioInputMenuWidgetConfig, AudioOutputMenuWidgetConfig, BluetoothMenuWidgetConfig, MenuWidget,
    NetworkMenuWidgetConfig, NetworkUsageMenuWidgetConfig, PowerProfilesMenuWidgetConfig,
    QuickActionsConfig, SpacerConfig,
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
            | MenuWidget::CpuUsage(_)
            | MenuWidget::MemoryUsage(_)
            | MenuWidget::GpuUsage(_)
            | MenuWidget::NetworkUsage(_)
            | MenuWidget::Bluetooth(_)
            | MenuWidget::AudioOutput(_)
            | MenuWidget::AudioInput(_)
            | MenuWidget::PowerProfiles(_)
            | MenuWidget::AppLauncher(_)
            | MenuWidget::Clipboard(_)
            | MenuWidget::Notifications(_)
            | MenuWidget::Processes(_)
            | MenuWidget::ThemePicker(_)
            | MenuWidget::Wallpaper(_)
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
        MenuWidget::AppLauncher(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::AppLauncher(height.into()))
                    }
                }),
        ),
        MenuWidget::Clipboard(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::Clipboard(height.into()))
                    }
                }),
        ),
        MenuWidget::Notifications(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::Notifications(height.into()))
                    }
                }),
        ),
        MenuWidget::Processes(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::Processes(height.into()))
                    }
                }),
        ),
        MenuWidget::ThemePicker(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::ThemePicker(height.into()))
                    }
                }),
        ),
        MenuWidget::Wallpaper(config) => navigator.push_controller(
            title,
            subtitle,
            ListHeightConfigModel::builder()
                .launch(config.list_height())
                .forward(sender, move |output| match output {
                    ListHeightConfigOutput::Changed(height) => {
                        on_change(MenuWidget::Wallpaper(height.into()))
                    }
                }),
        ),
        MenuWidget::CpuUsage(parts) => navigator.push_controller(
            title,
            subtitle,
            UsageConfigModel::builder()
                .launch(UsageConfigInit {
                    config: NetworkUsageMenuWidgetConfig {
                        parts: parts.clone(),
                        ..Default::default()
                    },
                    has_network_settings: false,
                })
                .forward(sender, move |output| match output {
                    UsageConfigOutput::Changed(c) => on_change(MenuWidget::CpuUsage(c.parts)),
                }),
        ),
        MenuWidget::MemoryUsage(parts) => navigator.push_controller(
            title,
            subtitle,
            UsageConfigModel::builder()
                .launch(UsageConfigInit {
                    config: NetworkUsageMenuWidgetConfig {
                        parts: parts.clone(),
                        ..Default::default()
                    },
                    has_network_settings: false,
                })
                .forward(sender, move |output| match output {
                    UsageConfigOutput::Changed(c) => on_change(MenuWidget::MemoryUsage(c.parts)),
                }),
        ),
        MenuWidget::GpuUsage(parts) => navigator.push_controller(
            title,
            subtitle,
            UsageConfigModel::builder()
                .launch(UsageConfigInit {
                    config: NetworkUsageMenuWidgetConfig {
                        parts: parts.clone(),
                        ..Default::default()
                    },
                    has_network_settings: false,
                })
                .forward(sender, move |output| match output {
                    UsageConfigOutput::Changed(c) => on_change(MenuWidget::GpuUsage(c.parts)),
                }),
        ),
        MenuWidget::NetworkUsage(config) => navigator.push_controller(
            title,
            subtitle,
            UsageConfigModel::builder()
                .launch(UsageConfigInit {
                    config: config.clone(),
                    has_network_settings: true,
                })
                .forward(sender, move |output| match output {
                    UsageConfigOutput::Changed(c) => on_change(MenuWidget::NetworkUsage(c)),
                }),
        ),
        _ => return None,
    };
    Some(id)
}
