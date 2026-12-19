use crate::common_widgets::option_list::{OptionItem, OptionsList};
use okshell_i18n::t;
use okshell_screenshot::OutputTarget;

#[derive(Debug, Clone)]
pub struct SaveOptionRow {
    pub value: OutputTarget,
    pub icon_name: String,
}

impl OptionItem for SaveOptionRow {
    fn label(&self) -> String {
        match self.value {
            OutputTarget::FileAndClipboard => t!("screenshot-menu-save-option-file-and-clipboard"),
            OutputTarget::File => t!("screenshot-menu-save-option-file"),
            OutputTarget::Clipboard => t!("screenshot-menu-save-option-clipboard"),
        }
    }

    fn icon_name(&self) -> Option<String> {
        match self.value {
            OutputTarget::FileAndClipboard => Some("screenshot-save-both-symbolic".to_string()),
            OutputTarget::File => Some("screenshot-save-file-symbolic".to_string()),
            OutputTarget::Clipboard => Some("screenshot-save-clipboard-symbolic".to_string()),
        }
    }
}

pub type SaveOptionsList = OptionsList<SaveOptionRow>;

/// Title of the save row; the options below it use the `screenshot-menu-save-option-*` strings.
pub fn save_target_label(target: &OutputTarget) -> String {
    match target {
        OutputTarget::FileAndClipboard => t!("screenshot-menu-save-file-and-clipboard"),
        OutputTarget::File => t!("screenshot-menu-save-file"),
        OutputTarget::Clipboard => t!("screenshot-menu-save-clipboard"),
    }
}
