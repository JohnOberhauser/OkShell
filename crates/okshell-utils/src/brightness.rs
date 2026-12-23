use okshell_common::watch;
use okshell_services::brightness_service;
use relm4::{Component, ComponentSender};
use std::sync::Arc;
use tracing::error;
use wayle_brightness::BacklightDevice;

pub fn get_brightness_icon(percentage: f64) -> &'static str {
    if percentage > 66f64 {
        "brightness-high-symbolic"
    } else if percentage > 33f64 {
        "brightness-medium-symbolic"
    } else {
        "brightness-low-symbolic"
    }
}

/// The backlight that brightness controls act on, if there is one.
pub fn primary_backlight() -> Option<Arc<BacklightDevice>> {
    brightness_service()?.primary.get()
}

/// Sets the primary backlight, from 0 to 1. Never goes all the way to 0, which
/// turns some screens off.
pub fn set_brightness_fraction(fraction: f64) {
    let Some(device) = primary_backlight() else {
        return;
    };
    let value = (fraction * f64::from(device.max_brightness)).round() as u32;
    tokio::spawn(async move {
        if let Err(e) = device.set_brightness(value.max(1)).await {
            error!(error = %e, "failed to set the brightness");
        }
    });
}

pub fn spawn_brightness_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    if let Some(service) = brightness_service() {
        let device = service.primary.get();

        if let Some(device) = device {
            let brightness = device.brightness.clone();

            watch!(sender, [brightness.watch(),], |out| {
                let _ = out.send(map_state());
            });
        }
    }
}
