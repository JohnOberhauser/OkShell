pub(crate) mod cpu;
pub(crate) mod disk;
pub(crate) mod gpu;
pub(crate) mod memory;
pub(crate) mod network;
pub(crate) mod process;

use std::time::Duration;

use tokio_util::sync::CancellationToken;
use wayle_core::Property;

use crate::{
    history::History,
    types::{CpuData, DiskData, GpuData, GpuUsageSample, MemoryData, NetworkData, NetworkRates},
};

/// Return type for spawning polling tasks, containing the child tokens for each.
pub(crate) struct PollingTokens {
    pub(crate) cpu: CancellationToken,
    pub(crate) memory: CancellationToken,
    pub(crate) disk: CancellationToken,
    pub(crate) network: CancellationToken,
    pub(crate) gpu: CancellationToken,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_polling_tasks(
    cancellation_token: &CancellationToken,
    cpu: &Property<CpuData>,
    memory: &Property<MemoryData>,
    disks: &Property<Vec<DiskData>>,
    network: &Property<Vec<NetworkData>>,
    gpus: &Property<Vec<GpuData>>,
    cpu_history: &History<f32>,
    memory_history: &History<f32>,
    network_history: &History<NetworkRates>,
    gpu_history: &History<Vec<GpuUsageSample>>,
    cpu_interval: Duration,
    memory_interval: Duration,
    disk_interval: Duration,
    network_interval: Duration,
    gpu_interval: Duration,
    cpu_temp_sensor: String,
) -> PollingTokens {
    let cpu_token = cancellation_token.child_token();
    let memory_token = cancellation_token.child_token();
    let disk_token = cancellation_token.child_token();
    let network_token = cancellation_token.child_token();
    let gpu_token = cancellation_token.child_token();

    cpu::spawn(
        cpu_token.clone(),
        cpu.clone(),
        cpu_history.clone(),
        cpu_interval,
        cpu_temp_sensor,
    );
    memory::spawn(
        memory_token.clone(),
        memory.clone(),
        memory_history.clone(),
        memory_interval,
    );
    disk::spawn(disk_token.clone(), disks.clone(), disk_interval);
    network::spawn(
        network_token.clone(),
        network.clone(),
        network_history.clone(),
        network_interval,
    );
    gpu::spawn(
        gpu_token.clone(),
        gpus.clone(),
        gpu_history.clone(),
        gpu_interval,
    );

    PollingTokens {
        cpu: cpu_token,
        memory: memory_token,
        disk: disk_token,
        network: network_token,
        gpu: gpu_token,
    }
}
