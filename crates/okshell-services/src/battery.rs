//! The PC's own batteries: their health, and the charge limit, which stops
//! charging early to make them last longer.
//!
//! These belong to each battery, while wayle-battery follows UPower's combined
//! one, so this talks to UPower directly. UPower picks the limit's percentage and
//! remembers whether it's on.

use futures::StreamExt;
use futures::stream::{self, Stream};
use std::sync::Arc;
use tokio::sync::watch;
use tokio_stream::wrappers::WatchStream;
use tracing::warn;
use zbus::{Connection, OwnedObjectPath, proxy};

/// UPower's `Type` for batteries.
const TYPE_BATTERY: u32 = 2;
/// Set in `ChargeThresholdSettingsSupported` if charging stops at
/// `ChargeEndThreshold`. Otherwise the firmware decides.
const SUPPORTS_END_THRESHOLD: u32 = 2;

#[proxy(
    interface = "org.freedesktop.UPower",
    default_service = "org.freedesktop.UPower",
    default_path = "/org/freedesktop/UPower"
)]
trait UPower {
    fn enumerate_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[proxy(
    interface = "org.freedesktop.UPower.Device",
    default_service = "org.freedesktop.UPower"
)]
trait Device {
    fn enable_charge_threshold(&self, enabled: bool) -> zbus::Result<()>;

    #[zbus(property, name = "Type")]
    fn device_type(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn power_supply(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn charge_threshold_supported(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn charge_threshold_enabled(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn charge_threshold_settings_supported(&self) -> zbus::Result<u32>;

    #[zbus(property)]
    fn charge_end_threshold(&self) -> zbus::Result<u32>;

    /// The kernel's name for it, like `BAT0`.
    #[zbus(property)]
    fn native_path(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn capacity(&self) -> zbus::Result<f64>;

    #[zbus(property)]
    fn charge_cycles(&self) -> zbus::Result<i32>;
}

/// The batteries that power the PC, leaving out those in things like mice.
async fn system_batteries(connection: &Connection) -> zbus::Result<Vec<DeviceProxy<'static>>> {
    let mut batteries = Vec::new();
    for path in UPowerProxy::new(connection)
        .await?
        .enumerate_devices()
        .await?
    {
        let device = DeviceProxy::builder(connection).path(path).build().await?;
        if device.device_type().await.unwrap_or(0) == TYPE_BATTERY
            && device.power_supply().await.unwrap_or(false)
        {
            batteries.push(device);
        }
    }
    Ok(batteries)
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatteryHealth {
    /// Like `BAT0`.
    pub name: String,
    /// How much it holds compared to when it was new, if known.
    pub percent: Option<f64>,
    /// How many full charges it has been through, if known.
    pub cycles: Option<u32>,
}

/// The health of each of the PC's batteries. It changes slowly, so there's
/// nothing to watch.
pub async fn battery_health() -> zbus::Result<Vec<BatteryHealth>> {
    battery_health_on(&Connection::system().await?).await
}

async fn battery_health_on(connection: &Connection) -> zbus::Result<Vec<BatteryHealth>> {
    let mut health = Vec::new();
    for battery in system_batteries(connection).await? {
        health.push(BatteryHealth {
            name: battery.native_path().await.unwrap_or_default(),
            // UPower uses 0 for unknown, and -1 for unknown cycles.
            percent: battery
                .capacity()
                .await
                .ok()
                .filter(|percent| *percent > 0.0),
            cycles: battery
                .charge_cycles()
                .await
                .ok()
                .and_then(|cycles| u32::try_from(cycles).ok())
                .filter(|cycles| *cycles > 0),
        });
    }
    Ok(health)
}

/// The charge limit of every battery that supports one, as a single switch.
pub struct ChargeLimitService {
    batteries: Vec<DeviceProxy<'static>>,
    percent: Option<u32>,
    enabled: watch::Sender<bool>,
}

impl ChargeLimitService {
    /// `None` if no battery supports a charge limit.
    pub async fn new() -> zbus::Result<Option<Arc<Self>>> {
        Self::new_on(Connection::system().await?).await
    }

    async fn new_on(connection: Connection) -> zbus::Result<Option<Arc<Self>>> {
        let mut batteries = Vec::new();
        let mut percents = Vec::new();
        let mut states = Vec::new();

        for device in system_batteries(&connection).await? {
            // Older UPower versions don't have the property.
            if !device.charge_threshold_supported().await.unwrap_or(false) {
                continue;
            }
            percents.push(end_percent(
                device
                    .charge_threshold_settings_supported()
                    .await
                    .unwrap_or(0),
                device.charge_end_threshold().await.unwrap_or(0),
            ));
            states.push(device.charge_threshold_enabled().await.unwrap_or(false));
            batteries.push(device);
        }

        if batteries.is_empty() {
            return Ok(None);
        }

        let (enabled, _) = watch::channel(all_on(&states));
        let service = Arc::new(Self {
            batteries,
            percent: common_percent(&percents),
            enabled,
        });

        let mut changes = Vec::new();
        for (index, battery) in service.batteries.iter().enumerate() {
            let battery_changes = battery.receive_charge_threshold_enabled_changed().await;
            changes.push(battery_changes.map(move |change| (index, change)));
        }
        let monitor = service.clone();
        tokio::spawn(async move {
            let mut changes = stream::select_all(changes);
            while let Some((index, change)) = changes.next().await {
                match change.get().await {
                    Ok(value) => {
                        states[index] = value;
                        let enabled = all_on(&states);
                        monitor.enabled.send_if_modified(|current| {
                            let changed = *current != enabled;
                            *current = enabled;
                            changed
                        });
                    }
                    Err(err) => warn!(error = %err, "cannot read ChargeThresholdEnabled"),
                }
            }
        });

        Ok(Some(service))
    }

    /// Whether the limit is on for all batteries.
    pub fn enabled(&self) -> bool {
        *self.enabled.borrow()
    }

    /// The charge the batteries stop at, if known.
    pub fn percent(&self) -> Option<u32> {
        self.percent
    }

    /// Yields the current value of [`enabled`](Self::enabled), then every change.
    pub fn watch(&self) -> impl Stream<Item = bool> + Send + 'static {
        WatchStream::new(self.enabled.subscribe())
    }

    /// Turns the limit on or off for all batteries. If one fails, the others are
    /// still changed.
    pub async fn set_enabled(&self, enabled: bool) -> zbus::Result<()> {
        let mut result = Ok(());
        for battery in &self.batteries {
            if let Err(err) = battery.enable_charge_threshold(enabled).await {
                result = Err(err);
            }
        }
        result
    }
}

fn all_on(states: &[bool]) -> bool {
    states.iter().all(|on| *on)
}

fn end_percent(settings: u32, end_threshold: u32) -> Option<u32> {
    (settings & SUPPORTS_END_THRESHOLD != 0 && (1..=100).contains(&end_threshold))
        .then_some(end_threshold)
}

/// The percentage, if every battery has the same one.
fn common_percent(percents: &[Option<u32>]) -> Option<u32> {
    let first = *percents.first()?;
    first.filter(|_| percents.iter().all(|percent| *percent == first))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_percentage_is_only_shown_when_it_applies() {
        assert_eq!(end_percent(3, 80), Some(80));
        // The firmware decides.
        assert_eq!(end_percent(4, 80), None);
        // UPower's value for "not set".
        assert_eq!(end_percent(3, u32::MAX), None);
        assert_eq!(end_percent(2, 0), None);

        assert_eq!(common_percent(&[Some(80), Some(80)]), Some(80));
        assert_eq!(common_percent(&[Some(80), Some(60)]), None);
        assert_eq!(common_percent(&[Some(80), None]), None);
    }
}

/// Runs against a stand-in for UPower on a private `dbus-daemon`. Ignored by
/// default, as that has to be installed. Run with
/// `cargo test -p okshell-services -- --ignored`.
#[cfg(test)]
mod bus_tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;
    use zbus::connection::{AuthMechanism, Builder};
    use zbus::object_server::SignalEmitter;
    use zbus::{fdo, interface};

    const CONFIG: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../wayle/wayle-systray/src/test_bus.conf"
    );

    struct Bus {
        daemon: Child,
        address: String,
    }

    impl Bus {
        fn start() -> Self {
            let mut daemon = Command::new("dbus-daemon")
                .args(["--config-file", CONFIG, "--nofork", "--print-address=1"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("dbus-daemon should be installed");
            let mut address = String::new();
            BufReader::new(daemon.stdout.take().unwrap())
                .read_line(&mut address)
                .unwrap();
            Self {
                daemon,
                address: address.trim().to_string(),
            }
        }

        async fn connect(&self) -> Connection {
            Builder::address(self.address.as_str())
                .auth_mechanism(AuthMechanism::Anonymous)
                .build()
                .await
                .unwrap()
        }

        /// Keep the returned connection, or UPower goes away.
        async fn upower(&self, devices: Vec<FakeDevice>) -> Connection {
            let connection = self.connect().await;
            let server = connection.object_server();
            let mut paths = Vec::new();
            for (index, device) in devices.into_iter().enumerate() {
                server.at(path(index), device).await.unwrap();
                paths.push(OwnedObjectPath::try_from(path(index)).unwrap());
            }
            server
                .at("/org/freedesktop/UPower", FakeUPower { paths })
                .await
                .unwrap();
            connection
                .request_name("org.freedesktop.UPower")
                .await
                .unwrap();
            connection
        }

        async fn service(&self) -> Option<Arc<ChargeLimitService>> {
            ChargeLimitService::new_on(self.connect().await)
                .await
                .unwrap()
        }
    }

    impl Drop for Bus {
        fn drop(&mut self) {
            let _ = self.daemon.kill();
            let _ = self.daemon.wait();
        }
    }

    fn path(index: usize) -> String {
        format!("/org/freedesktop/UPower/devices/device_{index}")
    }

    struct FakeUPower {
        paths: Vec<OwnedObjectPath>,
    }

    #[interface(name = "org.freedesktop.UPower")]
    impl FakeUPower {
        fn enumerate_devices(&self) -> Vec<OwnedObjectPath> {
            self.paths.clone()
        }
    }

    #[derive(Clone)]
    struct FakeDevice {
        device_type: u32,
        power_supply: bool,
        supported: bool,
        enabled: bool,
        denied: bool,
        capacity: f64,
        cycles: i32,
    }

    const BATTERY: FakeDevice = FakeDevice {
        device_type: TYPE_BATTERY,
        power_supply: true,
        supported: true,
        enabled: false,
        denied: false,
        capacity: 87.5,
        cycles: 312,
    };

    #[interface(name = "org.freedesktop.UPower.Device")]
    impl FakeDevice {
        async fn enable_charge_threshold(
            &mut self,
            enabled: bool,
            #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
        ) -> fdo::Result<()> {
            if self.denied {
                return Err(fdo::Error::AccessDenied("denied".to_string()));
            }
            self.enabled = enabled;
            self.charge_threshold_enabled_changed(&emitter).await?;
            Ok(())
        }

        #[zbus(property, name = "Type")]
        fn device_type(&self) -> u32 {
            self.device_type
        }

        #[zbus(property)]
        fn power_supply(&self) -> bool {
            self.power_supply
        }

        #[zbus(property)]
        fn charge_threshold_supported(&self) -> bool {
            self.supported
        }

        #[zbus(property)]
        fn charge_threshold_enabled(&self) -> bool {
            self.enabled
        }

        #[zbus(property)]
        fn charge_threshold_settings_supported(&self) -> u32 {
            3
        }

        #[zbus(property)]
        fn charge_end_threshold(&self) -> u32 {
            80
        }

        #[zbus(property)]
        fn native_path(&self) -> String {
            "BAT0".to_string()
        }

        #[zbus(property)]
        fn capacity(&self) -> f64 {
            self.capacity
        }

        #[zbus(property)]
        fn charge_cycles(&self) -> i32 {
            self.cycles
        }
    }

    async fn wait_for(service: &ChargeLimitService, expected: bool) {
        let mut values = Box::pin(service.watch());
        tokio::time::timeout(Duration::from_secs(5), async {
            while values.next().await != Some(expected) {}
        })
        .await
        .expect("the limit didn't change");
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs dbus-daemon"]
    async fn only_real_batteries_with_support_count() {
        let bus = Bus::start();
        let _upower = bus
            .upower(vec![
                FakeDevice {
                    device_type: 1,
                    ..BATTERY
                },
                FakeDevice {
                    power_supply: false,
                    ..BATTERY
                },
                FakeDevice {
                    supported: false,
                    ..BATTERY
                },
            ])
            .await;
        assert!(bus.service().await.is_none());
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs dbus-daemon"]
    async fn reads_the_health_of_the_pcs_batteries() {
        let bus = Bus::start();
        let mouse = FakeDevice {
            power_supply: false,
            ..BATTERY
        };
        let unknown = FakeDevice {
            capacity: 0.0,
            cycles: -1,
            ..BATTERY
        };
        let _upower = bus.upower(vec![mouse, BATTERY, unknown]).await;
        let health = |percent, cycles| BatteryHealth {
            name: "BAT0".to_string(),
            percent,
            cycles,
        };
        assert_eq!(
            battery_health_on(&bus.connect().await).await.unwrap(),
            [health(Some(87.5), Some(312)), health(None, None)]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs dbus-daemon"]
    async fn switches_every_battery() {
        let bus = Bus::start();
        let one_on = FakeDevice {
            enabled: true,
            ..BATTERY
        };
        let _upower = bus.upower(vec![BATTERY, one_on]).await;
        let service = bus.service().await.unwrap();
        assert!(!service.enabled());
        assert_eq!(service.percent(), Some(80));

        service.set_enabled(true).await.unwrap();
        wait_for(&service, true).await;
        service.set_enabled(false).await.unwrap();
        wait_for(&service, false).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs dbus-daemon"]
    async fn follows_changes_made_elsewhere() {
        let bus = Bus::start();
        let _upower = bus.upower(vec![BATTERY]).await;
        let service = bus.service().await.unwrap();
        let other = bus.service().await.unwrap();

        other.set_enabled(true).await.unwrap();
        wait_for(&service, true).await;
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs dbus-daemon"]
    async fn a_refused_change_is_an_error() {
        let bus = Bus::start();
        let denied = FakeDevice {
            denied: true,
            ..BATTERY
        };
        let _upower = bus.upower(vec![denied]).await;
        let service = bus.service().await.unwrap();

        assert!(service.set_enabled(true).await.is_err());
        assert!(!service.enabled());
    }
}
