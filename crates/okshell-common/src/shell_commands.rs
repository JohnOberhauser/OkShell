use std::sync::OnceLock;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug, Clone, Copy)]
pub enum ShellCommand {
    BarToggleTop,
    BarToggleBottom,
    BarToggleLeft,
    BarToggleRight,
    BarToggleAll(bool),
    BarRevealAll(bool),
    BarHideAll(bool),
}

static SENDER: OnceLock<UnboundedSender<ShellCommand>> = OnceLock::new();

pub fn register_shell_command_sender(tx: UnboundedSender<ShellCommand>) {
    let _ = SENDER.set(tx);
}

pub fn send_shell_command(cmd: ShellCommand) {
    if let Some(tx) = SENDER.get() {
        let _ = tx.send(cmd);
    }
}
