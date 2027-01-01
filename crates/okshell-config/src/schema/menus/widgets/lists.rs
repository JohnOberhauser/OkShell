//! Configs of the widgets that are a scrolling list. They all have the same options, but
//! each has its own defaults, so they can't share one type.

use reactive_stores::Store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How tall the list in a menu widget is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListHeight {
    pub expand_vertically: bool,
    pub min_height: u32,
}

macro_rules! list_widget_configs {
    ($( $name:ident { expand_vertically: $expand:literal, min_height: $min_height:literal } )*) => { $(
        #[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Store, JsonSchema)]
        #[serde(default)]
        pub struct $name {
            /// Let the list take up the free height in the menu.
            pub expand_vertically: bool,
            /// The minimum height of the list in pixels when it doesn't expand vertically.
            pub min_height: u32,
        }

        impl Default for $name {
            fn default() -> Self {
                Self { expand_vertically: $expand, min_height: $min_height }
            }
        }

        impl From<ListHeight> for $name {
            fn from(height: ListHeight) -> Self {
                Self {
                    expand_vertically: height.expand_vertically,
                    min_height: height.min_height,
                }
            }
        }

        impl $name {
            pub fn list_height(&self) -> ListHeight {
                ListHeight {
                    expand_vertically: self.expand_vertically,
                    min_height: self.min_height,
                }
            }
        }
    )* };
}

list_widget_configs! {
    AppLauncherMenuWidgetConfig { expand_vertically: true, min_height: 300 }
    ClipboardMenuWidgetConfig { expand_vertically: true, min_height: 300 }
    NotificationsMenuWidgetConfig { expand_vertically: true, min_height: 300 }
    ProcessesMenuWidgetConfig { expand_vertically: true, min_height: 300 }
    ThemePickerMenuWidgetConfig { expand_vertically: false, min_height: 160 }
    WallpaperMenuWidgetConfig { expand_vertically: true, min_height: 400 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::menus::MenuWidget;

    #[test]
    fn configs_from_before_the_options_still_load() {
        let widgets: Vec<MenuWidget> = serde_yaml::from_str(
            "[AppLauncher, Clipboard, Notifications, ThemePicker, Wallpaper, \
             Processes: { min_height: 500 }]",
        )
        .unwrap();
        let expected = [
            MenuWidget::AppLauncher(AppLauncherMenuWidgetConfig::default()),
            MenuWidget::Clipboard(ClipboardMenuWidgetConfig::default()),
            MenuWidget::Notifications(NotificationsMenuWidgetConfig::default()),
            MenuWidget::ThemePicker(ThemePickerMenuWidgetConfig::default()),
            MenuWidget::Wallpaper(WallpaperMenuWidgetConfig::default()),
            MenuWidget::Processes(ProcessesMenuWidgetConfig {
                min_height: 500,
                ..Default::default()
            }),
        ];
        assert_eq!(widgets, expected);
    }

    #[test]
    fn list_heights_survive_saving() {
        let height = ListHeight {
            expand_vertically: false,
            min_height: 220,
        };
        let widgets = vec![
            MenuWidget::Notifications(height.into()),
            MenuWidget::Wallpaper(height.into()),
        ];
        let yaml = serde_yaml::to_string(&widgets).unwrap();
        assert_eq!(
            serde_yaml::from_str::<Vec<MenuWidget>>(&yaml).unwrap(),
            widgets
        );
    }
}
