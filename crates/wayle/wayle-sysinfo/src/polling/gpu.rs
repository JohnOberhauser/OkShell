use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    str::FromStr,
    time::{Duration, Instant},
};

use nvml_wrapper::{
    Nvml,
    enum_wrappers::device::{Clock, TemperatureSensor},
    error::NvmlError,
};
use tokio::{task::spawn_blocking, time::interval};
use tokio_util::sync::CancellationToken;
use tracing::{debug, error, warn};
use wayle_core::Property;

use crate::{
    history::History,
    types::{GpuData, GpuUsageSample},
};

/// How long a GPU that could power down is left alone. Drivers do that after being
/// idle for some seconds, and reading a GPU counts as using it.
const REST: Duration = Duration::from_secs(20);
/// Usage in percent below which a GPU counts as idle.
const IDLE_USAGE: f32 = 5.0;
const PCI_IDS_PATHS: &[&str] = &["usr/share/hwdata/pci.ids", "usr/share/misc/pci.ids"];

pub(crate) fn spawn(
    token: CancellationToken,
    gpus: Property<Vec<GpuData>>,
    history: History<Vec<GpuUsageSample>>,
    poll_interval: Duration,
) {
    tokio::spawn(async move {
        let mut ticker = interval(poll_interval);
        let mut reader = GpuReader::new("/");

        loop {
            if !gpus.has_subscribers() {
                // An open NVML keeps an NVIDIA GPU from powering down.
                let nvml = reader.nvml.take();
                spawn_blocking(move || drop(nvml));

                tokio::select! {
                    _ = token.cancelled() => {
                        debug!("GPU polling cancelled");
                        return;
                    }
                    _ = gpus.wait_for_subscribers() => {}
                }
                ticker.reset();
            }

            if !gpus.has_subscribers() {
                continue;
            }

            // NVML can take a while, mostly the first time.
            let read = spawn_blocking(move || {
                let data = reader.read(Instant::now());
                (reader, data)
            });
            match read.await {
                Ok((returned, data)) => {
                    reader = returned;
                    let usage = data.iter().map(GpuUsageSample::from).collect();
                    history.record(Instant::now(), usage);
                    gpus.set(data);
                }
                Err(err) => {
                    error!(error = %err, "cannot read GPUs");
                    return;
                }
            }

            tokio::select! {
                _ = token.cancelled() => {
                    debug!("GPU polling cancelled");
                    return;
                }
                _ = ticker.tick() => {}
            }
        }
    });
}

/// Reads AMD GPUs from sysfs, and NVIDIA GPUs through the driver's NVML library.
struct GpuReader {
    root: PathBuf,
    names: HashMap<String, String>,
    /// Idle GPUs that aren't read for a while, with what they last reported.
    resting: HashMap<String, (Instant, GpuData)>,
    nvml: Option<Nvml>,
    nvml_failed: bool,
}

impl GpuReader {
    fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            names: HashMap::new(),
            resting: HashMap::new(),
            nvml: None,
            nvml_failed: false,
        }
    }

    fn read(&mut self, now: Instant) -> Vec<GpuData> {
        let Ok(entries) = fs::read_dir(self.root.join("sys/bus/pci/devices")) else {
            return Vec::new();
        };
        let mut nvml_needed = false;
        let mut gpus: Vec<GpuData> = entries
            .flatten()
            .filter_map(|entry| {
                let id = entry.file_name().into_string().ok()?;
                let gpu = self.read_gpu(id, &entry.path(), now)?;
                nvml_needed |= !gpu.asleep && !self.resting.contains_key(&gpu.id);
                Some(gpu)
            })
            .collect();
        if !nvml_needed {
            // While it's open, an NVIDIA GPU can't power down.
            self.nvml = None;
        }
        gpus.sort_by(|a, b| a.id.cmp(&b.id));
        gpus
    }

    fn read_gpu(&mut self, id: String, device: &Path, now: Instant) -> Option<GpuData> {
        // Display controllers.
        if !read_text(&device.join("class"))?.starts_with("0x03") {
            return None;
        }
        let driver = fs::read_link(device.join("driver")).ok()?;
        let driver = driver.file_name()?.to_str()?;
        if !matches!(driver, "amdgpu" | "nvidia") {
            return None;
        }

        let name = self
            .names
            .entry(id.clone())
            .or_insert_with(|| find_name(&self.root, device, driver))
            .clone();
        let gpu = GpuData {
            id,
            name,
            ..GpuData::default()
        };

        let power_state = read_text(&device.join("power/runtime_status"));
        if matches!(power_state.as_deref(), Some("suspended" | "suspending")) {
            self.resting.remove(&gpu.id);
            return Some(GpuData {
                asleep: true,
                ..gpu
            });
        }

        if let Some((until, last)) = self.resting.get(&gpu.id)
            && now < *until
        {
            return Some(last.clone());
        }

        let gpu = match driver {
            "nvidia" => self.read_nvidia(gpu),
            _ => read_amd(gpu, device),
        };
        let idle = gpu.usage_percent.is_none_or(|usage| usage < IDLE_USAGE);
        if idle && can_power_down(device) {
            self.resting
                .insert(gpu.id.clone(), (now + REST, gpu.clone()));
        } else {
            self.resting.remove(&gpu.id);
        }
        Some(gpu)
    }

    fn read_nvidia(&mut self, gpu: GpuData) -> GpuData {
        let result = match self.nvml.take() {
            Some(nvml) => Ok(nvml),
            None => Nvml::init(),
        }
        .and_then(|nvml| {
            let data = query_nvml(&nvml, gpu.clone())?;
            Ok((nvml, data))
        });

        match result {
            Ok((nvml, data)) => {
                self.nvml = Some(nvml);
                self.nvml_failed = false;
                data
            }
            // NVML is loaded again next time. This happens for example when the driver
            // was updated and the old one is still running, so it can keep failing.
            Err(err) => {
                if !self.nvml_failed {
                    warn!(error = %err, gpu = %gpu.name, "cannot read NVIDIA GPU");
                    self.nvml_failed = true;
                }
                gpu
            }
        }
    }
}

/// Whether the GPU powers down when it's idle, like the second one in many laptops.
/// One with a display connected stays on.
fn can_power_down(device: &Path) -> bool {
    let allowed = read_text(&device.join("power/control")).is_some_and(|mode| mode == "auto");
    allowed && !has_display(device)
}

fn has_display(device: &Path) -> bool {
    let subdirectories = |path: &Path| {
        fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
    };
    // E.g. drm/card1/card1-DP-1/status
    subdirectories(&device.join("drm"))
        .flat_map(|card| subdirectories(&card))
        .any(|connector| {
            read_text(&connector.join("status")).is_some_and(|status| status == "connected")
        })
}

fn query_nvml(nvml: &Nvml, gpu: GpuData) -> Result<GpuData, NvmlError> {
    let device = nvml.device_by_pci_bus_id(gpu.id.as_str())?;
    let memory = device.memory_info().ok();

    Ok(GpuData {
        name: device.name().unwrap_or(gpu.name),
        usage_percent: device.utilization_rates().ok().map(|u| u.gpu as f32),
        clock_mhz: device.clock_info(Clock::Graphics).ok(),
        memory_used_bytes: memory.as_ref().map(|m| m.used),
        memory_total_bytes: memory.as_ref().map(|m| m.total),
        temperature_celsius: device
            .temperature(TemperatureSensor::Gpu)
            .ok()
            .map(|t| t as f32),
        power_watts: device.power_usage().ok().map(|mw| mw as f32 / 1000.0),
        ..gpu
    })
}

fn read_amd(gpu: GpuData, device: &Path) -> GpuData {
    let sensors = fs::read_dir(device.join("hwmon"))
        .ok()
        .and_then(|mut entries| entries.next()?.ok())
        .map(|entry| entry.path());
    let sensor = |name: &str| read_number::<f64>(&sensors.as_ref()?.join(name));

    GpuData {
        usage_percent: read_number(&device.join("gpu_busy_percent")),
        clock_mhz: sensor("freq1_input").map(|hz| (hz / 1e6) as u32),
        memory_used_bytes: read_number(&device.join("mem_info_vram_used")),
        memory_total_bytes: read_number(&device.join("mem_info_vram_total")),
        temperature_celsius: sensor("temp1_input").map(|t| (t / 1e3) as f32),
        // Which of the two there is depends on the GPU.
        power_watts: sensor("power1_average")
            .or_else(|| sensor("power1_input"))
            .map(|uw| (uw / 1e6) as f32),
        ..gpu
    }
}

fn read_text(path: &Path) -> Option<String> {
    Some(fs::read_to_string(path).ok()?.trim().to_string())
}

fn read_number<T: FromStr>(path: &Path) -> Option<T> {
    read_text(path)?.parse().ok()
}

/// Looks up the model name, without needing the GPU to be awake.
fn find_name(root: &Path, device: &Path, driver: &str) -> String {
    let id = |file: &str| {
        let text = read_text(&device.join(file))?;
        u32::from_str_radix(text.trim_start_matches("0x"), 16).ok()
    };
    let lookup = || {
        let (vendor, model) = (id("vendor")?, id("device")?);
        // Tells models apart that share a PCI ID.
        let exact = id("revision").and_then(|revision| {
            let ids = read_lossy(&root.join("usr/share/libdrm/amdgpu.ids"))?;
            find_amd_name(&ids, model, revision)
        });
        if driver == "amdgpu" && exact.is_some() {
            return exact;
        }
        PCI_IDS_PATHS
            .iter()
            .find_map(|path| read_lossy(&root.join(path)))
            .and_then(|ids| find_pci_name(&ids, vendor, model))
    };

    lookup().unwrap_or_else(|| {
        let vendor = if driver == "nvidia" { "NVIDIA" } else { "AMD" };
        format!("{vendor} GPU")
    })
}

fn read_lossy(path: &Path) -> Option<String> {
    Some(String::from_utf8_lossy(&fs::read(path).ok()?).into_owned())
}

/// Finds a model in `amdgpu.ids`, which has lines like
/// `73BF, C0, AMD Radeon RX 6900 XT`, separated by commas and tabs.
fn find_amd_name(ids: &str, model: u32, revision: u32) -> Option<String> {
    ids.lines().find_map(|line| {
        let mut fields = line.splitn(3, ',').map(str::trim);
        let matches = u32::from_str_radix(fields.next()?, 16).ok()? == model
            && u32::from_str_radix(fields.next()?, 16).ok()? == revision;
        matches.then(|| fields.next().map(str::to_string))?
    })
}

/// Finds a model in `pci.ids`, where a vendor's line is followed by its models,
/// indented by a tab. Their marketing name is in brackets, if they have one.
fn find_pci_name(ids: &str, vendor: u32, model: u32) -> Option<String> {
    let vendor = format!("{vendor:04x}  ");
    let model = format!("\t{model:04x}  ");
    let name = ids
        .lines()
        .skip_while(|line| !line.starts_with(&vendor))
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(['\t', '#']))
        .find_map(|line| line.strip_prefix(&model))?;
    let marketing_name = name
        .split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(name, _)| name);
    Some(marketing_name.unwrap_or(name).trim().to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::{
        os::unix::fs::symlink,
        process,
        sync::atomic::{AtomicU32, Ordering},
    };

    use super::*;

    const PCI_IDS: &str = "# comment\n\
        1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\
        \t73bf  Navi 21 [Radeon RX 6800/6800 XT / 6900 XT]\n\
        \t\t1002 0e3a  Some board\n\
        \t164e  Raphael\n\
        10de  NVIDIA Corporation\n\
        \t2204  GA102 [GeForce RTX 3090]\n";
    const AMD_IDS: &str =
        "1.0.0\n73BF,\tC0,\tAMD Radeon RX 6900 XT\n73BF,\tC3,\tAMD Radeon RX 6800\n";

    /// A stand-in for the file system, removed when dropped.
    struct Root(PathBuf);

    impl Root {
        fn new() -> Self {
            static COUNT: AtomicU32 = AtomicU32::new(0);
            let count = COUNT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("wayle-gpu-{}-{count}", process::id()));
            let root = Self(path);
            root.write("usr/share/hwdata/pci.ids", PCI_IDS);
            root.write("usr/share/libdrm/amdgpu.ids", AMD_IDS);
            root
        }

        fn write(&self, path: &str, text: &str) {
            let path = self.0.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn device(&self, id: &str, driver: &str, files: &[(&str, &str)]) {
            let device = format!("sys/bus/pci/devices/{id}");
            for (name, text) in files {
                self.write(&format!("{device}/{name}"), &format!("{text}\n"));
            }
            symlink(
                format!("../../drivers/{driver}"),
                self.0.join(device).join("driver"),
            )
            .unwrap();
        }

        fn read(&self) -> Vec<GpuData> {
            GpuReader::new(&self.0).read(Instant::now())
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const AMD_CARD: &[(&str, &str)] = &[
        ("class", "0x030000"),
        ("vendor", "0x1002"),
        ("device", "0x73bf"),
        ("revision", "0xc0"),
        ("gpu_busy_percent", "11"),
        ("mem_info_vram_used", "1523478528"),
        ("mem_info_vram_total", "17163091968"),
        ("hwmon/hwmon3/freq1_input", "163000000"),
        ("hwmon/hwmon3/temp1_input", "59000"),
        ("hwmon/hwmon3/power1_average", "44000000"),
    ];

    #[test]
    fn amd_gpu_is_read() {
        let root = Root::new();
        root.device("0000:0a:00.0", "amdgpu", AMD_CARD);
        root.device("0000:00:14.0", "xhci_hcd", &[("class", "0x0c0330")]);
        root.device("0000:00:02.0", "i915", &[("class", "0x030000")]);

        let expected = GpuData {
            id: "0000:0a:00.0".into(),
            name: "AMD Radeon RX 6900 XT".into(),
            asleep: false,
            usage_percent: Some(11.0),
            clock_mhz: Some(163),
            memory_used_bytes: Some(1_523_478_528),
            memory_total_bytes: Some(17_163_091_968),
            temperature_celsius: Some(59.0),
            power_watts: Some(44.0),
        };
        assert_eq!(root.read(), [expected]);
    }

    #[test]
    fn missing_values_are_left_out() {
        let root = Root::new();
        let files = [
            ("class", "0x038000"),
            ("vendor", "0x1002"),
            ("device", "0x164e"),
            ("hwmon/hwmon0/power1_input", "12500000"),
        ];
        root.device("0000:0b:00.0", "amdgpu", &files);

        let gpus = root.read();
        assert_eq!(gpus[0].name, "Raphael");
        assert_eq!(gpus[0].power_watts, Some(12.5));
        assert_eq!(gpus[0].usage_percent, None);
        assert_eq!(gpus[0].memory_total_bytes, None);
    }

    #[test]
    fn sleeping_gpus_are_not_read() {
        let root = Root::new();
        let mut card = AMD_CARD.to_vec();
        card.push(("power/runtime_status", "suspended"));
        root.device("0000:0a:00.0", "amdgpu", &card);
        let nvidia = [
            ("class", "0x030200"),
            ("vendor", "0x10de"),
            ("device", "0x2204"),
            ("power/runtime_status", "suspended"),
        ];
        root.device("0000:01:00.0", "nvidia", &nvidia);

        let mut reader = GpuReader::new(&root.0);
        let gpus = reader.read(Instant::now());
        assert_eq!(gpus.len(), 2);
        assert_eq!(gpus[0].name, "GeForce RTX 3090");
        assert!(gpus.iter().all(|gpu| gpu.asleep));
        assert!(gpus.iter().all(|gpu| gpu.usage_percent.is_none()));
        assert!(!reader.nvml_failed, "NVML was loaded");
    }

    fn usage(gpus: &[GpuData]) -> Option<f32> {
        gpus[0].usage_percent
    }

    #[test]
    fn idle_gpu_is_left_alone_so_it_can_sleep() {
        const DEVICE: &str = "sys/bus/pci/devices/0000:0a:00.0";
        let root = Root::new();
        let mut card = AMD_CARD.to_vec();
        card.extend([
            ("power/control", "auto"),
            ("power/runtime_status", "active"),
            ("drm/card1/card1-DP-1/status", "disconnected"),
        ]);
        root.device("0000:0a:00.0", "amdgpu", &card);
        let set = |file: &str, text| root.write(&format!("{DEVICE}/{file}"), text);
        let mut reader = GpuReader::new(&root.0);
        let start = Instant::now();

        // Busy, so it's read every time.
        assert_eq!(usage(&reader.read(start)), Some(11.0));
        set("gpu_busy_percent", "0");
        assert_eq!(usage(&reader.read(start)), Some(0.0));

        // Idle, so it isn't read until the rest is over.
        set("gpu_busy_percent", "70");
        let almost = start + REST - Duration::from_secs(1);
        assert_eq!(usage(&reader.read(almost)), Some(0.0));
        assert_eq!(usage(&reader.read(start + REST)), Some(70.0));

        // Falling asleep during a rest is noticed, and so is waking up.
        set("gpu_busy_percent", "0");
        reader.read(start + REST);
        set("power/runtime_status", "suspended");
        assert!(reader.read(start + REST)[0].asleep);
        set("power/runtime_status", "active");
        set("gpu_busy_percent", "50");
        assert_eq!(usage(&reader.read(start + REST)), Some(50.0));
    }

    #[test]
    fn gpu_that_stays_on_is_always_read() {
        for (control, display) in [("auto", "connected"), ("on", "disconnected")] {
            let root = Root::new();
            let mut card = AMD_CARD.to_vec();
            card.extend([
                ("power/control", control),
                ("drm/card1/card1-DP-1/status", display),
            ]);
            root.device("0000:0a:00.0", "amdgpu", &card);
            let busy = "sys/bus/pci/devices/0000:0a:00.0/gpu_busy_percent";
            let mut reader = GpuReader::new(&root.0);
            let now = Instant::now();

            root.write(busy, "0");
            assert_eq!(usage(&reader.read(now)), Some(0.0));
            root.write(busy, "70");
            assert_eq!(usage(&reader.read(now)), Some(70.0), "{control} {display}");
        }
    }

    #[test]
    fn names_are_found() {
        let find = |vendor, model| find_pci_name(PCI_IDS, vendor, model);
        assert_eq!(find(0x10de, 0x2204).unwrap(), "GeForce RTX 3090");
        assert_eq!(find(0x1002, 0x164e).unwrap(), "Raphael");
        // Another vendor's model.
        assert_eq!(find(0x1002, 0x2204), None);
        assert_eq!(
            find_amd_name(AMD_IDS, 0x73bf, 0xc3).unwrap(),
            "AMD Radeon RX 6800"
        );
        assert_eq!(find_amd_name(AMD_IDS, 0x73bf, 0xff), None);
    }
}
