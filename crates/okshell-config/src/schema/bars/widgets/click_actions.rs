use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use okshell_i18n::t;

/// What a bar widget can do when it's clicked. Each widget has its own set of
/// actions, so only the ones that make sense for it can be configured.
pub trait ClickAction: Copy + PartialEq + Default + 'static {
    /// Every action, in the order shown in settings.
    const ALL: &'static [Self];
    const OPEN_MENU: Self;
    const RUN_COMMAND: Self;
    /// What a middle click does unless configured otherwise.
    const DEFAULT_MIDDLE: Self;

    fn display_name(self) -> String;
}

/// The action of one mouse button.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
#[schemars(rename = "{A}Config")]
pub struct ClickConfig<A: ClickAction> {
    pub action: A,
    /// The shell command to run when the action is `run_command`.
    pub command: String,
}

impl<A: ClickAction> ClickConfig<A> {
    fn new(action: A) -> Self {
        Self {
            action,
            command: String::new(),
        }
    }
}

/// What a bar widget does for each mouse button.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default)]
#[schemars(rename = "{A}s")]
pub struct ClickActions<A: ClickAction> {
    pub left_click: ClickConfig<A>,
    pub middle_click: ClickConfig<A>,
    pub right_click: ClickConfig<A>,
}

impl<A: ClickAction> Default for ClickActions<A> {
    fn default() -> Self {
        Self {
            left_click: ClickConfig::new(A::OPEN_MENU),
            middle_click: ClickConfig::new(A::DEFAULT_MIDDLE),
            right_click: ClickConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AudioClickAction {
    #[default]
    Nothing,
    OpenMenu,
    ToggleMute,
    RunCommand,
}

impl ClickAction for AudioClickAction {
    const ALL: &'static [Self] = &[
        Self::Nothing,
        Self::OpenMenu,
        Self::ToggleMute,
        Self::RunCommand,
    ];
    const OPEN_MENU: Self = Self::OpenMenu;
    const RUN_COMMAND: Self = Self::RunCommand;
    const DEFAULT_MIDDLE: Self = Self::ToggleMute;

    fn display_name(self) -> String {
        match self {
            Self::Nothing => t!("click-action-nothing"),
            Self::OpenMenu => t!("click-action-open-menu"),
            Self::ToggleMute => t!("click-action-toggle-mute"),
            Self::RunCommand => t!("click-action-run-command"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BluetoothClickAction {
    #[default]
    Nothing,
    OpenMenu,
    ToggleBluetooth,
    RunCommand,
}

impl ClickAction for BluetoothClickAction {
    const ALL: &'static [Self] = &[
        Self::Nothing,
        Self::OpenMenu,
        Self::ToggleBluetooth,
        Self::RunCommand,
    ];
    const OPEN_MENU: Self = Self::OpenMenu;
    const RUN_COMMAND: Self = Self::RunCommand;
    const DEFAULT_MIDDLE: Self = Self::Nothing;

    fn display_name(self) -> String {
        match self {
            Self::Nothing => t!("click-action-nothing"),
            Self::OpenMenu => t!("click-action-open-menu"),
            Self::ToggleBluetooth => t!("click-action-toggle-bluetooth"),
            Self::RunCommand => t!("click-action-run-command"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NetworkClickAction {
    #[default]
    Nothing,
    OpenMenu,
    // All networking, wired included. (Doc comments here would hide the
    // variants from the generated schema docs.)
    ToggleNetworking,
    // Only the Wi-Fi radio, like the airplane mode quick action.
    ToggleAirplaneMode,
    RunCommand,
}

impl ClickAction for NetworkClickAction {
    const ALL: &'static [Self] = &[
        Self::Nothing,
        Self::OpenMenu,
        Self::ToggleNetworking,
        Self::ToggleAirplaneMode,
        Self::RunCommand,
    ];
    const OPEN_MENU: Self = Self::OpenMenu;
    const RUN_COMMAND: Self = Self::RunCommand;
    const DEFAULT_MIDDLE: Self = Self::Nothing;

    fn display_name(self) -> String {
        match self {
            Self::Nothing => t!("click-action-nothing"),
            Self::OpenMenu => t!("click-action-open-menu"),
            Self::ToggleNetworking => t!("click-action-toggle-networking"),
            Self::ToggleAirplaneMode => t!("click-action-toggle-airplane-mode"),
            Self::RunCommand => t!("click-action-run-command"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::bars::BarWidget;

    #[test]
    fn widgets_without_config_keep_the_default_clicks() {
        let widget: BarWidget = serde_yaml::from_str("AudioOutput").unwrap();
        let BarWidget::AudioOutput(clicks) = widget else {
            panic!("{widget:?}");
        };
        assert_eq!(clicks.left_click.action, AudioClickAction::OpenMenu);
        assert_eq!(clicks.middle_click.action, AudioClickAction::ToggleMute);
        assert_eq!(clicks.right_click.action, AudioClickAction::Nothing);
    }

    #[test]
    fn partial_config_keeps_the_other_buttons_and_round_trips() {
        let widget: BarWidget = serde_yaml::from_str(
            "Network: { right_click: { action: run_command, command: nm-connection-editor } }",
        )
        .unwrap();
        let BarWidget::Network(clicks) = &widget else {
            panic!("{widget:?}");
        };
        assert_eq!(clicks.left_click.action, NetworkClickAction::OpenMenu);
        assert_eq!(clicks.right_click.action, NetworkClickAction::RunCommand);
        assert_eq!(clicks.right_click.command, "nm-connection-editor");

        let yaml = serde_yaml::to_string(&widget).unwrap();
        assert_eq!(serde_yaml::from_str::<BarWidget>(&yaml).unwrap(), widget);
    }
}
