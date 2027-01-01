use okshell_common::{watch, watch_cancellable};
use okshell_services::sys_info_service;
use relm4::{Component, ComponentSender};
use tokio_util::sync::CancellationToken;

const BYTES_PER_MB: f64 = 1024.0 * 1024.0;
const BYTES_PER_GB: f64 = 1024.0 * 1024.0 * 1024.0;

/// For example "12.3 / 32 GB".
pub fn format_used_of_total(used_bytes: u64, total_bytes: u64) -> String {
    format!(
        "{:.1} / {:.0} GB",
        used_bytes as f64 / BYTES_PER_GB,
        total_bytes as f64 / BYTES_PER_GB
    )
}

/// For example "345 MB" or "1.2 GB".
pub fn format_memory(bytes: u64) -> String {
    let bytes = bytes as f64;
    if bytes < BYTES_PER_GB {
        format!("{:.0} MB", bytes / BYTES_PER_MB)
    } else {
        format!("{:.1} GB", bytes / BYTES_PER_GB)
    }
}

pub fn spawn_cpu_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = sys_info_service();
    let cpu = service.cpu.clone();

    watch!(sender, [cpu.watch(),], |out| {
        let _ = out.send(map_state());
    });
}

pub fn spawn_memory_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = sys_info_service();
    let memory = service.memory.clone();

    watch!(sender, [memory.watch(),], |out| {
        let _ = out.send(map_state());
    });
}

pub fn spawn_disk_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = sys_info_service();
    let disks = service.disks.clone();

    watch!(sender, [disks.watch(),], |out| {
        let _ = out.send(map_state());
    });
}

pub fn spawn_network_usage_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = sys_info_service();
    let network = service.network.clone();

    watch!(sender, [network.watch(),], |out| {
        let _ = out.send(map_state());
    });
}

pub fn spawn_gpu_watcher<C>(
    sender: &ComponentSender<C>,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = sys_info_service();
    let gpus = service.gpus.clone();

    watch!(sender, [gpus.watch(),], |out| {
        let _ = out.send(map_state());
    });
}

/// Processes are only read while they are watched, which takes some work, so cancel this
/// while they aren't visible.
pub fn spawn_process_watcher<C>(
    sender: &ComponentSender<C>,
    cancellation_token: CancellationToken,
    map_state: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let processes = sys_info_service().processes.clone();

    watch_cancellable!(sender, cancellation_token, [processes.watch()], |out| {
        let _ = out.send(map_state());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_used_of_total_shows_gigabytes() {
        let gb = 1024 * 1024 * 1024;
        assert_eq!(format_used_of_total(gb * 3 / 2, gb * 32), "1.5 / 32 GB");
        assert_eq!(format_used_of_total(0, 0), "0.0 / 0 GB");
    }

    #[test]
    fn format_memory_picks_the_unit() {
        let mb = 1024 * 1024;
        assert_eq!(format_memory(345 * mb), "345 MB");
        assert_eq!(format_memory(1536 * mb), "1.5 GB");
    }
}
