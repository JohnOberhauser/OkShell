//! Turns the screens on, via `wlr-output-power-management-unstable-v1`.

use anyhow::{Context, Result};
use wayland_client::protocol::{wl_output::WlOutput, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
use wayland_protocols_wlr::output_power_management::v1::client::{
    zwlr_output_power_manager_v1::ZwlrOutputPowerManagerV1,
    zwlr_output_power_v1::{Mode, ZwlrOutputPowerV1},
};

#[derive(Default)]
struct AppData {
    manager: Option<ZwlrOutputPowerManagerV1>,
    outputs: Vec<WlOutput>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppData {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = event
        {
            match interface.as_str() {
                "zwlr_output_power_manager_v1" => {
                    state.manager = Some(registry.bind(name, 1, qh, ()));
                }
                "wl_output" => state.outputs.push(registry.bind(name, 1, qh, ())),
                _ => {}
            }
        }
    }
}

delegate_noop!(AppData: ZwlrOutputPowerManagerV1);
delegate_noop!(AppData: ignore ZwlrOutputPowerV1);
delegate_noop!(AppData: ignore WlOutput);

/// Turns on every screen. Blocks until the compositor has handled it.
pub(crate) fn turn_on_outputs() -> Result<()> {
    let conn = Connection::connect_to_env().context("cannot connect to Wayland")?;
    let mut queue = conn.new_event_queue();
    let qh = queue.handle();
    conn.display().get_registry(&qh, ());

    let mut data = AppData::default();
    queue.roundtrip(&mut data)?;
    let manager = data
        .manager
        .clone()
        .context("the compositor doesn't support zwlr_output_power_manager_v1")?;

    for output in &data.outputs {
        manager.get_output_power(output, &qh, ()).set_mode(Mode::On);
    }
    queue.roundtrip(&mut data)?;
    Ok(())
}
