use crate::common_widgets::option_list::{OptionItem, OptionsList};
use okshell_i18n::t;
use okshell_screenshot::RecordFormat;

#[derive(Debug, Clone)]
pub struct FormatOption {
    pub value: RecordFormat,
}

impl OptionItem for FormatOption {
    fn label(&self) -> String {
        match self.value {
            RecordFormat::Mp4 => t!("screen-record-format-option-mp4"),
            RecordFormat::Gif => t!("screen-record-format-option-gif"),
        }
    }

    fn icon_name(&self) -> Option<String> {
        Some(format_icon_name(self.value))
    }
}

pub type FormatOptionsList = OptionsList<FormatOption>;

/// Title of the format row; the options below it use `screen-record-format-option-*`.
pub fn format_row_label(format: RecordFormat) -> String {
    match format {
        RecordFormat::Mp4 => t!("screen-record-format-mp4"),
        RecordFormat::Gif => t!("screen-record-format-gif"),
    }
}

pub fn format_icon_name(format: RecordFormat) -> String {
    match format {
        RecordFormat::Mp4 => "camera-video-symbolic".into(),
        RecordFormat::Gif => "camera-photo-symbolic".into(),
    }
}
