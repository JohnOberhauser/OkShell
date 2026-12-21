use crate::common_widgets::option_list::{OptionItem, OptionsList};
use okshell_i18n::t;

#[derive(Debug, Clone)]
pub struct DelayOption {
    pub value: u32,
    pub icon_name: String,
}

impl OptionItem for DelayOption {
    fn label(&self) -> String {
        t!("screenshot-menu-delay-option", seconds = self.value)
    }

    fn icon_name(&self) -> Option<String> {
        Some(self.icon_name.clone())
    }
}

pub type DelayOptionsList = OptionsList<DelayOption>;

/// The delay choices offered by the screenshot and screen record menus, in seconds.
pub fn delay_options() -> Vec<DelayOption> {
    [0, 1, 3, 5, 10]
        .into_iter()
        .map(|value| DelayOption {
            value,
            icon_name: "stopwatch-symbolic".into(),
        })
        .collect()
}
