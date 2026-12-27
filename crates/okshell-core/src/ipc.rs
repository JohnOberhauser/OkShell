use crate::relm_app::{Shell, ShellInput};
use okshell_cache::wallpaper::set_wallpaper;
use okshell_common::shell_commands::{ShellCommand, register_shell_command_sender};
use okshell_services::{brightness_service, compositor_service};
use okshell_session::session_lock::session_lock;
use okshell_settings::{close_settings, open_settings};
use okshell_utils::audio::{decrease_output_volume, increase_output_volume, toggle_output_mute};
use okshell_utils::shell_apps::open_inspector;
use relm4::ComponentSender;
use relm4::gtk::glib;
use std::path::PathBuf;
use tokio::sync::mpsc;
use wayle_brightness::Percentage;
use zbus::connection;
use zbus::interface;

pub fn init_ipc_shell_service(sender: &ComponentSender<Shell>) {
    let (shell_tx, mut shell_rx) = mpsc::unbounded_channel();

    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel();
    register_shell_command_sender(cmd_tx);
    let forward_tx = shell_tx.clone();
    glib::spawn_future_local(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            let _ = forward_tx.send(cmd.into());
        }
    });

    tokio::spawn(start_shell_service(shell_tx));

    let app_sender = sender.input_sender().clone();
    glib::spawn_future_local(async move {
        while let Some(cmd) = shell_rx.recv().await {
            match cmd {
                IPCCommand::Quit => app_sender.emit(ShellInput::Quit),
                IPCCommand::AppLauncher => {
                    app_sender.emit(ShellInput::ToggleAppLauncher(focused_output().await));
                }
                IPCCommand::QuickSettings => {
                    app_sender.emit(ShellInput::ToggleQuickSettings(focused_output().await));
                }
                IPCCommand::Clock => {
                    app_sender.emit(ShellInput::ToggleClockMenu(focused_output().await));
                }
                IPCCommand::Clipboard => {
                    app_sender.emit(ShellInput::ToggleClipboard(focused_output().await));
                }
                IPCCommand::Notifications => {
                    app_sender.emit(ShellInput::ToggleNotifications(focused_output().await));
                }
                IPCCommand::Screenshot => {
                    app_sender.emit(ShellInput::ToggleScreenshotMenu(focused_output().await));
                }
                IPCCommand::Wallpaper => {
                    app_sender.emit(ShellInput::ToggleWallpaperMenu(focused_output().await));
                }
                IPCCommand::Network => {
                    app_sender.emit(ShellInput::ToggleNetworkMenu(focused_output().await));
                }
                IPCCommand::Bluetooth => {
                    app_sender.emit(ShellInput::ToggleBluetoothMenu(focused_output().await));
                }
                IPCCommand::AudioOutput => {
                    app_sender.emit(ShellInput::ToggleAudioOutputMenu(focused_output().await));
                }
                IPCCommand::AudioInput => {
                    app_sender.emit(ShellInput::ToggleAudioInputMenu(focused_output().await));
                }
                IPCCommand::Battery => {
                    app_sender.emit(ShellInput::ToggleBatteryMenu(focused_output().await));
                }
                IPCCommand::SystemInfo => {
                    app_sender.emit(ShellInput::ToggleSystemInfoMenu(focused_output().await));
                }
                IPCCommand::Media => {
                    app_sender.emit(ShellInput::ToggleMediaMenu(focused_output().await));
                }
                IPCCommand::CloseAllMenus => app_sender.emit(ShellInput::CloseAllMenus),
                IPCCommand::VolumeUp => {
                    increase_output_volume().await;
                }
                IPCCommand::VolumeDown => {
                    decrease_output_volume().await;
                }
                IPCCommand::Mute => {
                    toggle_output_mute().await;
                }
                IPCCommand::BrightnessUp => {
                    if let Some(brightness_service) = brightness_service()
                        && let Some(primary) = brightness_service.primary.get()
                    {
                        let current_brightness = primary.percentage().value();
                        let max_brightness: f64 = 100.0;
                        let new_brightness = max_brightness.min(current_brightness + 5.0);
                        let _ = primary
                            .set_percentage(Percentage::new(new_brightness))
                            .await;
                    }
                }
                IPCCommand::BrightnessDown => {
                    if let Some(brightness_service) = brightness_service()
                        && let Some(primary) = brightness_service.primary.get()
                    {
                        let current_brightness = primary.percentage().value();
                        let min_brightness: f64 = 0.0;
                        let new_brightness = min_brightness.max(current_brightness - 5.0);
                        let _ = primary
                            .set_percentage(Percentage::new(new_brightness))
                            .await;
                    }
                }
                IPCCommand::SetWallpaper(path) => {
                    set_wallpaper(&path);
                }
                IPCCommand::Lock => {
                    session_lock().lock();
                }
                IPCCommand::CheckLock(reply) => {
                    let _ = reply.send(session_lock().is_locked());
                }
                IPCCommand::Screenshare(reply, payload) => {
                    app_sender.emit(ShellInput::ToggleScreenshareMenu(
                        focused_output().await,
                        reply,
                        payload,
                    ));
                }
                IPCCommand::OpenSettings => {
                    open_settings();
                }
                IPCCommand::CloseSettings => {
                    close_settings();
                }
                IPCCommand::Inspect => {
                    open_inspector();
                }
                IPCCommand::BarToggleTop => {
                    app_sender.emit(ShellInput::BarToggleTop(focused_output().await));
                }
                IPCCommand::BarToggleBottom => {
                    app_sender.emit(ShellInput::BarToggleBottom(focused_output().await));
                }
                IPCCommand::BarToggleLeft => {
                    app_sender.emit(ShellInput::BarToggleLeft(focused_output().await));
                }
                IPCCommand::BarToggleRight => {
                    app_sender.emit(ShellInput::BarToggleRight(focused_output().await));
                }
                IPCCommand::BarToggleAll(exclude_hidden_by_default) => {
                    app_sender.emit(ShellInput::BarToggleAll(
                        focused_output().await,
                        exclude_hidden_by_default,
                    ));
                }
                IPCCommand::BarRevealAll(exclude_hidden_by_default) => {
                    app_sender.emit(ShellInput::BarRevealAll(
                        focused_output().await,
                        exclude_hidden_by_default,
                    ));
                }
                IPCCommand::BarHideAll(exclude_hidden_by_default) => {
                    app_sender.emit(ShellInput::BarHideAll(
                        focused_output().await,
                        exclude_hidden_by_default,
                    ));
                }
            }
        }
    });
}

/// Connector name of the output to act on.
async fn focused_output() -> Option<String> {
    compositor_service().focused_output().await
}

impl From<ShellCommand> for IPCCommand {
    fn from(cmd: ShellCommand) -> Self {
        match cmd {
            ShellCommand::BarToggleTop => IPCCommand::BarToggleTop,
            ShellCommand::BarToggleBottom => IPCCommand::BarToggleBottom,
            ShellCommand::BarToggleLeft => IPCCommand::BarToggleLeft,
            ShellCommand::BarToggleRight => IPCCommand::BarToggleRight,
            ShellCommand::BarToggleAll(x) => IPCCommand::BarToggleAll(x),
            ShellCommand::BarRevealAll(x) => IPCCommand::BarRevealAll(x),
            ShellCommand::BarHideAll(x) => IPCCommand::BarHideAll(x),
        }
    }
}

enum IPCCommand {
    Quit,
    QuickSettings,
    AppLauncher,
    Clock,
    Clipboard,
    Notifications,
    Screenshot,
    Wallpaper,
    Network,
    Bluetooth,
    AudioOutput,
    AudioInput,
    Battery,
    SystemInfo,
    Media,
    CloseAllMenus,
    VolumeUp,
    VolumeDown,
    Mute,
    BrightnessUp,
    BrightnessDown,
    SetWallpaper(PathBuf),
    Lock,
    CheckLock(tokio::sync::oneshot::Sender<bool>),
    Screenshare(tokio::sync::oneshot::Sender<String>, String),
    OpenSettings,
    CloseSettings,
    Inspect,
    BarToggleTop,
    BarToggleBottom,
    BarToggleLeft,
    BarToggleRight,
    BarToggleAll(bool),
    BarRevealAll(bool),
    BarHideAll(bool),
}

struct IPCService {
    tx: mpsc::UnboundedSender<IPCCommand>,
}

impl IPCService {
    pub fn new(tx: mpsc::UnboundedSender<IPCCommand>) -> Self {
        Self { tx }
    }
}

#[interface(name = "com.okshell.Shell")]
impl IPCService {
    async fn quit(&self) {
        let _ = self.tx.send(IPCCommand::Quit);
    }
    async fn quick_settings(&self) {
        let _ = self.tx.send(IPCCommand::QuickSettings);
    }
    async fn app_launcher(&self) {
        let _ = self.tx.send(IPCCommand::AppLauncher);
    }
    async fn clock(&self) {
        let _ = self.tx.send(IPCCommand::Clock);
    }
    async fn clipboard(&self) {
        let _ = self.tx.send(IPCCommand::Clipboard);
    }
    async fn notifications(&self) {
        let _ = self.tx.send(IPCCommand::Notifications);
    }
    async fn screenshot(&self) {
        let _ = self.tx.send(IPCCommand::Screenshot);
    }
    async fn wallpaper(&self) {
        let _ = self.tx.send(IPCCommand::Wallpaper);
    }
    async fn network(&self) {
        let _ = self.tx.send(IPCCommand::Network);
    }
    async fn bluetooth(&self) {
        let _ = self.tx.send(IPCCommand::Bluetooth);
    }
    async fn audio_output(&self) {
        let _ = self.tx.send(IPCCommand::AudioOutput);
    }
    async fn audio_input(&self) {
        let _ = self.tx.send(IPCCommand::AudioInput);
    }
    async fn battery(&self) {
        let _ = self.tx.send(IPCCommand::Battery);
    }

    async fn system_info(&self) {
        let _ = self.tx.send(IPCCommand::SystemInfo);
    }
    async fn media(&self) {
        let _ = self.tx.send(IPCCommand::Media);
    }
    async fn close_all_menus(&self) {
        let _ = self.tx.send(IPCCommand::CloseAllMenus);
    }
    async fn volume_up(&self) {
        let _ = self.tx.send(IPCCommand::VolumeUp);
    }
    async fn volume_down(&self) {
        let _ = self.tx.send(IPCCommand::VolumeDown);
    }
    async fn mute(&self) {
        let _ = self.tx.send(IPCCommand::Mute);
    }
    async fn brightness_up(&self) {
        let _ = self.tx.send(IPCCommand::BrightnessUp);
    }
    async fn brightness_down(&self) {
        let _ = self.tx.send(IPCCommand::BrightnessDown);
    }
    async fn set_wallpaper(&self, path: &str) {
        let _ = self.tx.send(IPCCommand::SetWallpaper(PathBuf::from(path)));
    }
    async fn lock(&self) {
        let _ = self.tx.send(IPCCommand::Lock);
    }
    async fn check_lock(&self) -> bool {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let _ = self.tx.send(IPCCommand::CheckLock(tx));
        rx.await.unwrap_or(false)
    }
    async fn screenshare(&self, payload: &str) -> String {
        let (tx, rx) = tokio::sync::oneshot::channel();
        let _ = self
            .tx
            .send(IPCCommand::Screenshare(tx, payload.to_string()));
        rx.await.unwrap_or(String::new())
    }
    async fn open_settings(&self) {
        let _ = self.tx.send(IPCCommand::OpenSettings);
    }
    async fn close_settings(&self) {
        let _ = self.tx.send(IPCCommand::CloseSettings);
    }
    async fn inspect(&self) {
        let _ = self.tx.send(IPCCommand::Inspect);
    }
    async fn bar_toggle_top(&self) {
        let _ = self.tx.send(IPCCommand::BarToggleTop);
    }
    async fn bar_toggle_bottom(&self) {
        let _ = self.tx.send(IPCCommand::BarToggleBottom);
    }
    async fn bar_toggle_left(&self) {
        let _ = self.tx.send(IPCCommand::BarToggleLeft);
    }
    async fn bar_toggle_right(&self) {
        let _ = self.tx.send(IPCCommand::BarToggleRight);
    }
    async fn bar_toggle_all(&self, exclude_hidden_by_default: bool) {
        let _ = self
            .tx
            .send(IPCCommand::BarToggleAll(exclude_hidden_by_default));
    }
    async fn bar_reveal_all(&self, exclude_hidden_by_default: bool) {
        let _ = self
            .tx
            .send(IPCCommand::BarRevealAll(exclude_hidden_by_default));
    }
    async fn bar_hide_all(&self, exclude_hidden_by_default: bool) {
        let _ = self
            .tx
            .send(IPCCommand::BarHideAll(exclude_hidden_by_default));
    }
}

async fn start_shell_service(tx: mpsc::UnboundedSender<IPCCommand>) -> zbus::Result<()> {
    let service = IPCService::new(tx);
    let _connection = connection::Builder::session()
        .name("com.okshell.Shell")
        .serve_at("/com/okshell/Shell", service)
        .build()
        .await?;
    std::future::pending::<()>().await;
    Ok(())
}
