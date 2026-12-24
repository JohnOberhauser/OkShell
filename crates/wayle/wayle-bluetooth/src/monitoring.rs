use std::sync::Arc;

use futures::StreamExt;
use tokio::sync::{Mutex, broadcast};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use wayle_core::{Property, PropertyStream, ROOT_PATH, remove_and_cancel};
use wayle_traits::{Reactive, ServiceMonitoring};
use zbus::{Connection, OwnedObjectPath, fdo::ObjectManagerProxy};

use super::{
    agent,
    bluez::BluezOwner,
    core::{
        adapter::{Adapter, LiveAdapterParams},
        device::{Device, LiveDeviceParams},
    },
    error::Error,
    service::BluetoothService,
    types::{
        ADAPTER_INTERFACE, BATTERY_INTERFACE, BLUEZ_SERVICE, DEVICE_INTERFACE, ServiceNotification,
        agent::{PairingRequest, PairingResponder},
    },
};
use crate::proxy::battery::Battery1Proxy;

impl ServiceMonitoring for BluetoothService {
    type Error = Error;

    async fn start_monitoring(&self) -> Result<(), Self::Error> {
        let object_manager =
            ObjectManagerProxy::new(&self.zbus_connection, BLUEZ_SERVICE, ROOT_PATH).await?;

        monitor_agent(
            &self.zbus_connection,
            self.bluez_owner.clone(),
            self.cancellation_token.child_token(),
            &self.pairing_responder,
            &self.pairing_request,
        );
        monitor_devices(
            &self.zbus_connection,
            &object_manager,
            self.bluez_owner.clone(),
            self.cancellation_token.child_token(),
            &self.devices,
            &self.notifier_tx,
        )
        .await?;
        monitor_adapters(
            &self.zbus_connection,
            &object_manager,
            self.bluez_owner.clone(),
            self.cancellation_token.child_token(),
            &self.adapters,
        )
        .await?;
        monitor_primary_adapter(
            &self.primary_adapter,
            &self.adapters,
            self.cancellation_token.clone(),
        )
        .await?;
        monitor_available(
            &self.available,
            &self.primary_adapter,
            self.cancellation_token.clone(),
        )
        .await?;
        monitor_enabled(
            &self.enabled,
            &self.primary_adapter,
            self.cancellation_token.clone(),
        )
        .await?;
        monitor_connected(
            &self.connected,
            &self.devices,
            self.notifier_tx.subscribe(),
            self.cancellation_token.clone(),
        )
        .await?;

        Ok(())
    }
}

/// Registers the pairing agent again when BlueZ restarts, which also ends any
/// pairing that was under way.
fn monitor_agent(
    connection: &Connection,
    mut bluez_owner: BluezOwner,
    cancellation_token: CancellationToken,
    pairing_responder: &Arc<Mutex<Option<PairingResponder>>>,
    pairing_request: &Property<Option<PairingRequest>>,
) {
    let connection = connection.clone();
    let pairing_responder = pairing_responder.clone();
    let pairing_request = pairing_request.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth agent monitoring cancelled");
                    return;
                }
                Ok(()) = bluez_owner.changed() => {
                    let running = bluez_owner.borrow_and_update().is_some();
                    *pairing_responder.lock().await = None;
                    pairing_request.set(None);
                    if running && let Err(error) = agent::register(&connection).await {
                        warn!(error = %error, "cannot register Bluetooth pairing agent");
                    }
                }
            }
        }
    });
}

/// The objects BlueZ has with an interface.
async fn object_paths(
    object_manager: &ObjectManagerProxy<'_>,
    interface: &str,
) -> Vec<OwnedObjectPath> {
    match object_manager.get_managed_objects().await {
        Ok(objects) => objects
            .into_iter()
            .filter(|(_, interfaces)| interfaces.contains_key(interface))
            .map(|(path, _)| path)
            .collect(),
        Err(error) => {
            warn!(error = %error, "cannot load Bluetooth objects");
            Vec::new()
        }
    }
}

async fn monitor_devices(
    connection: &Connection,
    object_manager: &ObjectManagerProxy<'static>,
    mut bluez_owner: BluezOwner,
    cancellation_token: CancellationToken,
    devices: &Property<Vec<Arc<Device>>>,
    notifier_tx: &broadcast::Sender<ServiceNotification>,
) -> Result<(), Error> {
    let mut interfaces_added = object_manager.receive_interfaces_added().await?;
    let mut interfaces_removed = object_manager.receive_interfaces_removed().await?;
    let object_manager = object_manager.clone();
    let devices_prop = devices.clone();
    let connection = connection.clone();
    let notifier_tx = notifier_tx.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                // What a stopped BlueZ still sent comes before it stopping.
                biased;
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'devices' monitoring cancelled");
                    return;
                }
                Some(added) = interfaces_added.next() => {
                    let Ok(args) = added.args() else {
                        continue;
                    };
                    let interfaces = &args.interfaces_and_properties;
                    let device_added = interfaces.contains_key(DEVICE_INTERFACE);
                    let battery_added = interfaces.contains_key(BATTERY_INTERFACE);
                    if !device_added && !battery_added {
                        continue;
                    }

                    let object_path: OwnedObjectPath = args.object_path.into();

                    if device_added {
                        handle_device_added(
                            &connection,
                            cancellation_token.child_token(),
                            &devices_prop,
                            object_path.clone(),
                            &notifier_tx,
                        )
                        .await;
                    }
                    if battery_added {
                        handle_device_battery_added(&connection, &devices_prop, object_path).await;
                    }
                }
                Some(removed) = interfaces_removed.next() => {
                    let Ok(args) = removed.args() else {
                        continue;
                    };
                    let device_removed = args.interfaces.iter().any(|i| i.as_str() == DEVICE_INTERFACE);
                    let battery_removed =
                        args.interfaces.iter().any(|i| i.as_str() == BATTERY_INTERFACE);
                    if !device_removed && !battery_removed {
                        continue;
                    }
                    let object_path: OwnedObjectPath = args.object_path.into();

                    if device_removed {
                        remove_and_cancel!(devices_prop, object_path);
                    } else if battery_removed {
                        handle_device_battery_removed(&devices_prop, object_path);
                    }
                }
                Ok(()) = bluez_owner.changed() => {
                    let running = bluez_owner.borrow_and_update().is_some();
                    for device in devices_prop.get() {
                        if let Some(token) = &device.cancellation_token {
                            token.cancel();
                        }
                    }
                    devices_prop.set(Vec::new());
                    if running {
                        for path in object_paths(&object_manager, DEVICE_INTERFACE).await {
                            handle_device_added(
                                &connection,
                                cancellation_token.child_token(),
                                &devices_prop,
                                path,
                                &notifier_tx,
                            )
                            .await;
                        }
                    }
                    let _ = notifier_tx.send(ServiceNotification::DeviceConnectionChanged);
                }
            }
        }
    });

    Ok(())
}

async fn monitor_adapters(
    connection: &Connection,
    object_manager: &ObjectManagerProxy<'static>,
    mut bluez_owner: BluezOwner,
    cancellation_token: CancellationToken,
    adapters: &Property<Vec<Arc<Adapter>>>,
) -> Result<(), Error> {
    let mut interfaces_added = object_manager.receive_interfaces_added().await?;
    let mut interfaces_removed = object_manager.receive_interfaces_removed().await?;

    let object_manager = object_manager.clone();
    let adapters_prop = adapters.clone();
    let connection = connection.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                // What a stopped BlueZ still sent comes before it stopping.
                biased;
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'adapter' monitoring cancelled");
                    return;
                }
                Some(added) = interfaces_added.next() => {
                    let Ok(args) = added.args() else {
                        continue;
                    };
                    if !args.interfaces_and_properties.contains_key(ADAPTER_INTERFACE) {
                        continue;
                    }
                    let object_path: OwnedObjectPath = args.object_path.into();

                    handle_adapter_added(
                        &connection,
                        cancellation_token.child_token(),
                        &adapters_prop,
                        object_path,
                    )
                    .await;
                }
                Some(removed) = interfaces_removed.next() => {
                    let Ok(args) = removed.args() else {
                        continue;
                    };
                    if !args.interfaces.iter().any(|i| i.as_str() == ADAPTER_INTERFACE) {
                        continue;
                    }
                    let object_path: OwnedObjectPath = args.object_path.into();
                    remove_and_cancel!(adapters_prop, object_path);
                }
                Ok(()) = bluez_owner.changed() => {
                    let running = bluez_owner.borrow_and_update().is_some();
                    for adapter in adapters_prop.get() {
                        if let Some(token) = &adapter.cancellation_token {
                            token.cancel();
                        }
                    }
                    adapters_prop.set(Vec::new());
                    if running {
                        for path in object_paths(&object_manager, ADAPTER_INTERFACE).await {
                            handle_adapter_added(
                                &connection,
                                cancellation_token.child_token(),
                                &adapters_prop,
                                path,
                            )
                            .await;
                        }
                    }
                }
            }
        }
    });

    Ok(())
}

async fn monitor_primary_adapter(
    primary_adapter: &Property<Option<Arc<Adapter>>>,
    adapters: &Property<Vec<Arc<Adapter>>>,
    cancellation_token: CancellationToken,
) -> Result<(), Error> {
    let primary_adapter_prop = primary_adapter.clone();
    let adapters_prop = adapters.clone();

    tokio::spawn(async move {
        let mut adapters_stream = adapters_prop.watch();
        loop {
            tokio::select! {
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'primary_adapter' monitoring cancelled");
                    return;
                }
                Some(adapters) = adapters_stream.next() => {
                    let current_primary = primary_adapter_prop.get();

                    let new_primary = select_primary_adapter(current_primary.clone(), &adapters);
                    // `set` would keep the old one if the paths are the same, but after
                    // a restart of BlueZ that one is no longer updated.
                    if new_primary.as_ref().map(Arc::as_ptr)
                        != current_primary.as_ref().map(Arc::as_ptr)
                    {
                        primary_adapter_prop.replace(new_primary);
                    }
                }
            }
        }
    });

    Ok(())
}

fn select_primary_adapter(
    current: Option<Arc<Adapter>>,
    adapters: &[Arc<Adapter>],
) -> Option<Arc<Adapter>> {
    if adapters.is_empty() {
        return None;
    }

    let Some(current) = current else {
        return find_best_adapter(adapters);
    };

    let Some(current) = adapters
        .iter()
        .find(|a| a.object_path == current.object_path)
        .cloned()
    else {
        return find_best_adapter(adapters);
    };

    if current.powered.get() {
        return Some(current);
    }

    adapters
        .iter()
        .find(|a| a.powered.get())
        .cloned()
        .or(Some(current))
}

fn find_best_adapter(adapters: &[Arc<Adapter>]) -> Option<Arc<Adapter>> {
    adapters
        .iter()
        .find(|a| a.powered.get())
        .or_else(|| adapters.first())
        .cloned()
}

async fn monitor_enabled(
    enabled: &Property<bool>,
    primary_adapter: &Property<Option<Arc<Adapter>>>,
    cancellation_token: CancellationToken,
) -> Result<(), Error> {
    let enabled_prop = enabled.clone();
    let primary_adapter_prop = primary_adapter.clone();

    tokio::spawn(async move {
        let mut primary_stream = primary_adapter_prop.watch();
        let mut current_powered_stream: Option<PropertyStream<bool>> = None;

        loop {
            tokio::select! {
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'enabled' monitor cancelled");
                    return;
                }
                Some(primary) = primary_stream.next() => {
                    current_powered_stream = primary
                        .as_ref()
                        .map(|a| Box::new(a.powered.watch()) as PropertyStream<bool>);
                    enabled_prop.set(primary.as_ref().is_some_and(|a| a.powered.get()));
                }
                Some(powered) = async {
                    match &mut current_powered_stream {
                        Some(stream) => stream.next().await,
                        None => std::future::pending().await
                    }
                } => {
                    enabled_prop.set(powered);
                }
            }
        }
    });

    Ok(())
}

async fn monitor_available(
    available: &Property<bool>,
    primary_adapter: &Property<Option<Arc<Adapter>>>,
    cancellation_token: CancellationToken,
) -> Result<(), Error> {
    let available_prop = available.clone();
    let primary_adapter_prop = primary_adapter.clone();

    tokio::spawn(async move {
        let mut primary_stream = primary_adapter_prop.watch();

        loop {
            tokio::select! {
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'available' monitor cancelled");
                    return;
                }
                Some(primary) = primary_stream.next() => {
                    available_prop.set(primary.is_some());
                }
            }
        }
    });

    Ok(())
}

async fn monitor_connected(
    connected: &Property<Vec<String>>,
    devices: &Property<Vec<Arc<Device>>>,
    mut notifier_rx: broadcast::Receiver<ServiceNotification>,
    cancellation_token: CancellationToken,
) -> Result<(), Error> {
    let devices_prop = devices.clone();
    let connected_prop = connected.clone();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancellation_token.cancelled() => {
                    debug!("Bluetooth 'connected' monitor cancelled");
                    return;
                }
                Ok(notif) = notifier_rx.recv() => {
                    match notif {
                        ServiceNotification::DeviceConnectionChanged => {
                            handle_device_connection_changed(devices_prop.clone(), connected_prop.clone())
                            .await;
                        }
                    }
                }
            }
        }
    });

    Ok(())
}

async fn handle_device_added(
    connection: &Connection,
    cancellation_token: CancellationToken,
    devices: &Property<Vec<Arc<Device>>>,
    object_path: OwnedObjectPath,
    notifier_tx: &broadcast::Sender<ServiceNotification>,
) {
    let mut device_list = devices.get();
    if !device_list
        .iter()
        .any(|device| device.object_path == object_path)
        && let Ok(created_device) = Device::get_live(LiveDeviceParams {
            connection,
            path: object_path,
            cancellation_token: &cancellation_token,
            notifier_tx,
        })
        .await
    {
        device_list.push(created_device);
        devices.set(device_list);
    }
}

async fn handle_device_battery_added(
    connection: &Connection,
    devices: &Property<Vec<Arc<Device>>>,
    object_path: OwnedObjectPath,
) {
    let Some(device) = devices
        .get()
        .into_iter()
        .find(|device| device.object_path == object_path)
    else {
        return;
    };

    let Ok(proxy) = Battery1Proxy::new(connection, &object_path).await else {
        return;
    };

    device.battery_percentage.set(proxy.percentage().await.ok());
}

fn handle_device_battery_removed(
    devices: &Property<Vec<Arc<Device>>>,
    object_path: OwnedObjectPath,
) {
    if let Some(device) = devices
        .get()
        .into_iter()
        .find(|device| device.object_path == object_path)
    {
        device.battery_percentage.set(None);
    }
}

async fn handle_adapter_added(
    connection: &Connection,
    cancellation_token: CancellationToken,
    adapters: &Property<Vec<Arc<Adapter>>>,
    object_path: OwnedObjectPath,
) {
    let mut adapters_list = adapters.get();
    if !adapters_list
        .iter()
        .any(|adapter| adapter.object_path == object_path)
        && let Ok(created_adapter) = Adapter::get_live(LiveAdapterParams {
            connection,
            path: object_path,
            cancellation_token: &cancellation_token,
        })
        .await
    {
        adapters_list.push(created_adapter);
        adapters.set(adapters_list);
    }
}

async fn handle_device_connection_changed(
    devices: Property<Vec<Arc<Device>>>,
    connected: Property<Vec<String>>,
) {
    let connected_devices = devices
        .get()
        .iter()
        .filter_map(|device| {
            if device.connected.get() {
                Some(device.address.get())
            } else {
                None
            }
        })
        .collect();

    connected.set(connected_devices);
}
