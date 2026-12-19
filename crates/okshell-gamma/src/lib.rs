mod ramp;
mod schedule;
mod service;
mod wayland;

pub use service::GammaService;
pub use wayland::GammaManager;

use std::sync::OnceLock;

use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::night_light::NightLightStoreFields;
use reactive_graph::effect::Effect;
use reactive_graph::traits::{Get, GetUntracked};

pub use okshell_config::schema::night_light::{
    TEMPERATURE_MAX as TEMP_MAX, TEMPERATURE_MIN as TEMP_MIN,
};

#[derive(Debug, Clone, PartialEq)]
pub struct GammaState {
    pub enabled: bool,
    /// Temperature applied while the night light is off.
    pub default_temp: u32,
    /// Temperature applied while the night light is on.
    pub night_temp: u32,
}

impl GammaState {
    /// The temperature that should currently be applied to the outputs.
    pub fn target_temp(&self) -> u32 {
        if self.enabled {
            self.night_temp
        } else {
            self.default_temp
        }
    }
}

static GAMMA: OnceLock<GammaService> = OnceLock::new();

/// The shared gamma service. Started on first use with the configured
/// temperatures, which it then follows as the config changes, and with the
/// night light schedule running.
///
/// Must first be called from the GTK main thread, since it sets up the
/// config effects and the schedule timer.
pub fn gamma_service() -> &'static GammaService {
    GAMMA.get_or_init(|| {
        let night_light = config_manager().config().night_light();
        let initial = GammaState {
            enabled: false,
            default_temp: clamp_temp(night_light.clone().default_temperature().get_untracked()),
            night_temp: clamp_temp(night_light.night_temperature().get_untracked()),
        };
        let service = GammaService::start(initial).expect("failed to start gamma service");

        let s = service.clone();
        Effect::new(move |_| {
            let temp = config_manager()
                .config()
                .night_light()
                .default_temperature()
                .get();
            s.set_default_temp(temp);
        });

        let s = service.clone();
        Effect::new(move |_| {
            let temp = config_manager()
                .config()
                .night_light()
                .night_temperature()
                .get();
            s.set_night_temp(temp);
        });

        schedule::start(service.clone());

        service
    })
}

pub(crate) fn clamp_temp(temp_k: u32) -> u32 {
    temp_k.clamp(TEMP_MIN, TEMP_MAX)
}
