/// GPU metrics snapshot. What the GPU doesn't report is `None`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GpuData {
    /// PCI address (e.g., "0000:0a:00.0").
    pub id: String,

    /// Model name (e.g., "AMD Radeon RX 6900 XT").
    pub name: String,

    /// Whether the GPU is powered down to save energy. It isn't read then, as that
    /// would wake it.
    pub asleep: bool,

    /// Usage percentage (0.0 - 100.0).
    pub usage_percent: Option<f32>,

    /// Clock speed of the GPU core in MHz.
    pub clock_mhz: Option<u32>,

    /// Used VRAM in bytes.
    pub memory_used_bytes: Option<u64>,

    /// Total VRAM in bytes.
    pub memory_total_bytes: Option<u64>,

    /// Temperature in Celsius.
    pub temperature_celsius: Option<f32>,

    /// Power draw in watts.
    pub power_watts: Option<f32>,
}

/// One GPU's usage at some point in time.
#[derive(Debug, Clone, PartialEq)]
pub struct GpuUsageSample {
    /// PCI address, same as [`GpuData::id`].
    pub id: String,

    /// Usage percentage (0.0 - 100.0). Zero while the GPU is asleep, `None` if it
    /// doesn't report its usage.
    pub usage_percent: Option<f32>,
}

impl From<&GpuData> for GpuUsageSample {
    fn from(gpu: &GpuData) -> Self {
        Self {
            id: gpu.id.clone(),
            usage_percent: if gpu.asleep {
                Some(0.0)
            } else {
                gpu.usage_percent
            },
        }
    }
}
