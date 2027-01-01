use crate::menus::menu::{MenuModel, MenuOutput};
use crate::menus::menu_widgets::app_launcher::app_launcher::{
    AppLauncherInit, AppLauncherModel, AppLauncherOutput,
};
use crate::menus::menu_widgets::audio_in::audio_in_menu_widget::{
    AudioInMenuWidgetInit, AudioInMenuWidgetModel, AudioInMenuWidgetOutput,
};
use crate::menus::menu_widgets::audio_out::audio_out_menu_widget::{
    AudioOutMenuWidgetInit, AudioOutMenuWidgetModel, AudioOutMenuWidgetOutput,
};
use crate::menus::menu_widgets::bluetooth::bluetooth_menu_widget::{
    BluetoothMenuWidgetInit, BluetoothMenuWidgetModel, BluetoothMenuWidgetOutput,
};
use crate::menus::menu_widgets::brightness::{BrightnessInit, BrightnessModel};
use crate::menus::menu_widgets::calendar::{CalendarInit, CalendarModel};
use crate::menus::menu_widgets::clipboard::clipboard::{
    ClipboardInit, ClipboardModel, ClipboardOutput,
};
use crate::menus::menu_widgets::clock::{ClockInit, ClockModel};
use crate::menus::menu_widgets::clock_tools::clock_tools::{ClockToolsInit, ClockToolsModel};
use crate::menus::menu_widgets::container::{ContainerInit, ContainerModel};
use crate::menus::menu_widgets::date::{DateInit, DateModel};
use crate::menus::menu_widgets::divider::{DividerMenuWidgetInit, DividerMenuWidgetModel};
use crate::menus::menu_widgets::media_player::media_players::{
    MediaPlayersInit, MediaPlayersModel,
};
use crate::menus::menu_widgets::network::network_menu_widget::{
    NetworkMenuWidgetInit, NetworkMenuWidgetModel, NetworkMenuWidgetOutput,
};
use crate::menus::menu_widgets::notifications::notifications::{
    NotificationsInit, NotificationsModel, NotificationsOutput,
};
use crate::menus::menu_widgets::power_profile::power_profile_menu_widget::{
    PowerProfileMenuWidgetInit, PowerProfileMenuWidgetModel,
};
use crate::menus::menu_widgets::quick_action::quick_actions::{
    QuickActionsInit, QuickActionsModel, QuickActionsOutput,
};
use crate::menus::menu_widgets::screen_record::screen_record_menu_widget::{
    ScreenRecordMenuWidgetInit, ScreenRecordMenuWidgetModel, ScreenRecordMenuWidgetOutput,
};
use crate::menus::menu_widgets::screenshot::screenshot_menu_widget::{
    ScreenshotMenuWidgetInit, ScreenshotMenuWidgetModel, ScreenshotMenuWidgetOutput,
};
use crate::menus::menu_widgets::spacer::{SpacerInit, SpacerModel};
use crate::menus::menu_widgets::sysinfo::battery::{BatteryInit, BatteryModel};
use crate::menus::menu_widgets::sysinfo::cpu_usage::{CpuUsageInit, CpuUsageModel};
use crate::menus::menu_widgets::sysinfo::disk_usage::{DiskUsageInit, DiskUsageModel};
use crate::menus::menu_widgets::sysinfo::gpu_usage::{GpuUsageInit, GpuUsageModel};
use crate::menus::menu_widgets::sysinfo::memory_usage::{MemoryUsageInit, MemoryUsageModel};
use crate::menus::menu_widgets::sysinfo::network_usage::{NetworkUsageInit, NetworkUsageModel};
use crate::menus::menu_widgets::sysinfo::processes::{ProcessesInit, ProcessesModel};
use crate::menus::menu_widgets::theme_picker::theme_picker_menu_widget::{
    ThemePickerMenuWidgetInit, ThemePickerMenuWidgetModel,
};
use crate::menus::menu_widgets::user::{UserInit, UserModel};
use crate::menus::menu_widgets::wallpaper::wallpaper_menu_widget::{
    WallpaperMenuWidgetInit, WallpaperMenuWidgetModel,
};
use crate::menus::menu_widgets::weather::weather::{WeatherInit, WeatherModel};
use crate::menus::menu_widgets::weather::weather_daily_graph::{
    WeatherDailyGraphInit, WeatherDailyGraphModel,
};
use crate::menus::menu_widgets::weather::weather_hourly_graph::{
    WeatherHourlyGraphInit, WeatherHourlyGraphModel,
};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_config::schema::menus::MenuWidget;
use relm4::{Component, ComponentSender, gtk};

pub fn build_widget(
    menu_widget: &MenuWidget,
    orientation: gtk::Orientation,
    sender: &ComponentSender<MenuModel>,
) -> Box<dyn GenericWidgetController> {
    match menu_widget {
        MenuWidget::AppLauncher(config) => Box::new(
            AppLauncherModel::builder()
                .launch(AppLauncherInit {
                    height: config.list_height(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    AppLauncherOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::AudioInput(config) => Box::new(
            AudioInMenuWidgetModel::builder()
                .launch(AudioInMenuWidgetInit {
                    config: config.clone(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    AudioInMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::AudioOutput(config) => Box::new(
            AudioOutMenuWidgetModel::builder()
                .launch(AudioOutMenuWidgetInit {
                    config: config.clone(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    AudioOutMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::Battery => Box::new(BatteryModel::builder().launch(BatteryInit {}).detach()),
        MenuWidget::Bluetooth(config) => Box::new(
            BluetoothMenuWidgetModel::builder()
                .launch(BluetoothMenuWidgetInit {
                    config: config.clone(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    BluetoothMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::Brightness => Box::new(
            BrightnessModel::builder()
                .launch(BrightnessInit {})
                .detach(),
        ),
        MenuWidget::Calendar => Box::new(CalendarModel::builder().launch(CalendarInit {}).detach()),
        MenuWidget::Clipboard(config) => Box::new(
            ClipboardModel::builder()
                .launch(ClipboardInit {
                    height: config.list_height(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    ClipboardOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::Clock => Box::new(ClockModel::builder().launch(ClockInit {}).detach()),
        MenuWidget::ClockTools(config) => Box::new(
            ClockToolsModel::builder()
                .launch(ClockToolsInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::CpuUsage(config) => Box::new(
            CpuUsageModel::builder()
                .launch(CpuUsageInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::Date => Box::new(DateModel::builder().launch(DateInit {}).detach()),
        MenuWidget::DiskUsage => {
            Box::new(DiskUsageModel::builder().launch(DiskUsageInit {}).detach())
        }
        MenuWidget::Divider => Box::new(
            DividerMenuWidgetModel::builder()
                .launch(DividerMenuWidgetInit { orientation })
                .detach(),
        ),
        MenuWidget::GpuUsage(config) => Box::new(
            GpuUsageModel::builder()
                .launch(GpuUsageInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::MediaPlayer => Box::new(
            MediaPlayersModel::builder()
                .launch(MediaPlayersInit {})
                .detach(),
        ),
        MenuWidget::MemoryUsage(config) => Box::new(
            MemoryUsageModel::builder()
                .launch(MemoryUsageInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::Network(config) => Box::new(
            NetworkMenuWidgetModel::builder()
                .launch(NetworkMenuWidgetInit {
                    config: config.clone(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    NetworkMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::NetworkUsage(config) => Box::new(
            NetworkUsageModel::builder()
                .launch(NetworkUsageInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::Notifications(config) => Box::new(
            NotificationsModel::builder()
                .launch(NotificationsInit {
                    height: config.list_height(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    NotificationsOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::PowerProfiles(config) => Box::new(
            PowerProfileMenuWidgetModel::builder()
                .launch(PowerProfileMenuWidgetInit {
                    config: config.clone(),
                })
                .detach(),
        ),
        MenuWidget::Processes(config) => Box::new(
            ProcessesModel::builder()
                .launch(ProcessesInit {
                    height: config.list_height(),
                })
                .detach(),
        ),
        MenuWidget::QuickActions(config) => Box::new(
            QuickActionsModel::builder()
                .launch(QuickActionsInit {
                    config: config.clone(),
                })
                .forward(sender.output_sender(), |msg| match msg {
                    QuickActionsOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::Container(config) => Box::new(
            ContainerModel::builder()
                .launch(ContainerInit {
                    config: config.clone(),
                    menu_sender: sender.clone(),
                })
                .detach(),
        ),
        MenuWidget::Screenshots => Box::new(
            ScreenshotMenuWidgetModel::builder()
                .launch(ScreenshotMenuWidgetInit {})
                .forward(sender.output_sender(), |msg| match msg {
                    ScreenshotMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::ScreenRecording => Box::new(
            ScreenRecordMenuWidgetModel::builder()
                .launch(ScreenRecordMenuWidgetInit {})
                .forward(sender.output_sender(), |msg| match msg {
                    ScreenRecordMenuWidgetOutput::CloseMenu => MenuOutput::CloseMenu,
                }),
        ),
        MenuWidget::Spacer(config) => Box::new(
            SpacerModel::builder()
                .launch(SpacerInit {
                    config: config.clone(),
                    orientation,
                })
                .detach(),
        ),
        MenuWidget::ThemePicker(config) => Box::new(
            ThemePickerMenuWidgetModel::builder()
                .launch(ThemePickerMenuWidgetInit {
                    height: config.list_height(),
                })
                .detach(),
        ),
        MenuWidget::User => Box::new(UserModel::builder().launch(UserInit {}).detach()),
        MenuWidget::Wallpaper(config) => Box::new(
            WallpaperMenuWidgetModel::builder()
                .launch(WallpaperMenuWidgetInit {
                    thumbnail_width: 180,
                    thumbnail_height: 120,
                    height: config.list_height(),
                })
                .detach(),
        ),
        MenuWidget::Weather => Box::new(WeatherModel::builder().launch(WeatherInit {}).detach()),
        MenuWidget::WeatherDailyGraph => Box::new(
            WeatherDailyGraphModel::builder()
                .launch(WeatherDailyGraphInit {})
                .detach(),
        ),
        MenuWidget::WeatherHourlyGraph => Box::new(
            WeatherHourlyGraphModel::builder()
                .launch(WeatherHourlyGraphInit {})
                .detach(),
        ),
    }
}
