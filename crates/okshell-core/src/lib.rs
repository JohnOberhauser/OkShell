mod ipc;
mod monitors;
mod relm_app;

use crate::relm_app::{Shell, ShellInit};
use any_spawner::Executor;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use okshell_config::schema::notifications::NotificationsStoreFields;
use okshell_config::schema::theme::{IconsStoreFields, ThemeStoreFields};
use okshell_idle::inhibitor::IdleInhibitor;
use okshell_services::weather_service;
use reactive_graph::effect::Effect;
use reactive_graph::traits::{Get, GetUntracked};
use relm4::prelude::*;
use std::cell::Cell;
use std::error::Error;
use std::sync::OnceLock;
use tokio::runtime::Runtime;
use tracing::info;
use wayle_weather::{LocationQuery, TemperatureUnit};

static TOKIO_RT: OnceLock<Runtime> = OnceLock::new();

fn tokio_rt() -> &'static Runtime {
    TOKIO_RT.get_or_init(|| Runtime::new().expect("tokio runtime"))
}

/// Makes sure that memory used for large images goes back to the system once it's
/// freed.
///
/// glibc does this for allocations above a certain size, but raises that size up to
/// 32 MB when such an allocation is freed. After that, decoded wallpapers count as
/// small, and each thread that decoded one can keep that much memory around. Setting
/// the size turns off this adjustment.
fn return_freed_images_to_system() {
    #[cfg(target_env = "gnu")]
    // SAFETY: only changes a setting of the allocator, before there are other threads.
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 1024 * 1024);
    }
}

pub fn run() -> Result<(), Box<dyn Error>> {
    return_freed_images_to_system();

    let start = std::time::Instant::now();
    info!("Welcome to OkShell!");

    Executor::init_glib().expect("Executor could not be initialized.");

    let config_manager = okshell_config::config_manager::config_manager();
    config_manager.watch_config();
    okshell_config::custom_themes::custom_themes().watch();

    // Initialize the effects in the wallpaper store
    let _ = okshell_cache::wallpaper::wallpaper_store();

    okshell_wallpaper::cycle::start();

    // Start the gamma service now, so the configured temperature and the night
    // light schedule apply from startup rather than when the menu is built.
    let _ = okshell_gamma::gamma_service();

    let location_query = LocationQuery::from(
        config_manager
            .config()
            .general()
            .weather_location_query()
            .get_untracked(),
    );

    let temperature_units = TemperatureUnit::from(
        config_manager
            .config()
            .general()
            .temperature_unit()
            .get_untracked(),
    );

    tokio_rt().block_on(async {
        okshell_services::init_services(location_query, temperature_units).await
    })?;

    // After the services, so a timer that ran out can show its notification.
    okshell_timers::start();

    tokio_rt().spawn(async move {
        let _ = IdleInhibitor::global().init().await;
    });

    tokio_rt().spawn(okshell_removable_disks::run_removable_disks_service());

    Effect::new(move |_| {
        let theme = config_manager
            .config()
            .theme()
            .icons()
            .shell_icon_theme()
            .get();
        gtk::Settings::default()
            .unwrap()
            .set_gtk_icon_theme_name(Some(theme.as_str()));
    });

    // skip first run
    let initialized = Cell::new(false);
    Effect::new(move |_| {
        let location_query = config_manager
            .config()
            .general()
            .weather_location_query()
            .get();
        if !initialized.get() {
            initialized.set(true);
            return;
        }
        let weather = weather_service();
        weather.set_location(LocationQuery::from(location_query));
    });

    // skip first run
    let initialized = Cell::new(false);
    Effect::new(move |_| {
        let temp_unit = config_manager.config().general().temperature_unit().get();
        if !initialized.get() {
            initialized.set(true);
            return;
        }
        let weather = weather_service();
        weather.set_units(TemperatureUnit::from(temp_unit));
    });

    Effect::new(move |_| {
        let patterns = config_manager.config().notifications().blocked_apps().get();
        okshell_services::notification_service().set_blocklist(patterns);
    });

    let app = RelmApp::new("okshell.main");
    // Needs GTK, which creating the app initializes.
    turn_off_font_hinting();
    info!("Startup completed in {:?}", start.elapsed());
    app.run::<Shell>(ShellInit {});

    info!("Goodbye!");

    Ok(())
}

/// Draws text without hinting, so that GTK redraws all of it.
///
/// Hinting can make letters a pixel taller. GTK (as of 4.24) doesn't count that pixel when
/// it works out which area text covers, so the top row of letters can disappear or stay
/// behind when something near them is redrawn. GTK only allows changing hinting when font
/// rendering is set to manual. Apart from hinting, this is the same as automatic.
fn turn_off_font_hinting() {
    let Some(settings) = gtk::Settings::default() else {
        return;
    };
    settings.set_gtk_xft_hinting(0);
    settings.set_gtk_hint_font_metrics(false);
    settings.set_gtk_font_rendering(gtk::FontRendering::Manual);
}
