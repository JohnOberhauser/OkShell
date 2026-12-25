use crate::bus::bus_command_with_reply;
use crate::portal::Portal;
use anyhow::{Context, bail};
use okshell_screenshare::ShareSelection;
use std::io::{IsTerminal, Read};

mod bus;
mod portal;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (portal, request) = match std::env::var_os("XDPH_WINDOW_SHARING_LIST") {
        Some(windows) => Portal::from_hyprland(&windows.to_string_lossy()),
        None => Portal::from_stdin(&read_stdin()?)?,
    };

    let request = serde_json::to_string(&request)?;
    let reply: String = bus_command_with_reply("Screenshare", &request)
        .await
        .context("Failed to ask OkShell what to share")?;
    let selection: Option<ShareSelection> = if reply.is_empty() {
        None
    } else {
        Some(serde_json::from_str(&reply).context("OkShell sent an invalid reply")?)
    };

    if let Some(reply) = portal.reply(selection.as_ref()) {
        println!("{reply}");
    }
    Ok(())
}

fn read_stdin() -> anyhow::Result<String> {
    let mut stdin = std::io::stdin();
    if stdin.is_terminal() {
        bail!("okshellshare is started by a desktop portal when an app shares the screen");
    }
    let mut input = Vec::new();
    stdin.read_to_end(&mut input)?;
    // Titles of windows can contain anything.
    Ok(String::from_utf8_lossy(&input).into_owned())
}
