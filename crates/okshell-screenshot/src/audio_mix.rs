//! Mixing several audio sources into one for wf-recorder, which only records a
//! single `--audio` source.
//!
//! A temporary null sink is created and each source is looped back into it with
//! `pactl` (from libpulse, which wf-recorder already depends on; PipeWire serves
//! it through pipewire-pulse). wf-recorder then records the sink's monitor. The
//! modules are unloaded when the [`AudioMix`] is dropped.

use anyhow::{Context, Result, bail};
use std::process::Command;

/// Name of the temporary sink. Its monitor (`<name>.monitor`) is what gets
/// recorded; UIs listing audio sources should hide it.
pub const AUDIO_MIX_SINK_NAME: &str = "okshell-record-mix";

/// Keeps the mix's `pactl` modules loaded; unloads them on drop.
pub(crate) struct AudioMix {
    module_ids: Vec<String>,
}

impl AudioMix {
    pub(crate) fn new(sources: &[String]) -> Result<Self> {
        // A crash mid-recording can leave a previous mix behind.
        unload_stale_modules();

        let mut mix = AudioMix {
            module_ids: Vec::new(),
        };
        // If any step fails, dropping `mix` unloads what was already loaded.
        mix.load(&[
            "module-null-sink",
            &format!("sink_name={AUDIO_MIX_SINK_NAME}"),
            "sink_properties=device.description=OkShell-recording-mix",
        ])?;
        for source in sources {
            mix.load(&[
                "module-loopback",
                &format!("source={source}"),
                &format!("sink={AUDIO_MIX_SINK_NAME}"),
                "latency_msec=20",
                "source_dont_move=true",
                "sink_dont_move=true",
            ])?;
        }
        Ok(mix)
    }

    /// The source to pass to wf-recorder's `--audio`.
    pub(crate) fn source(&self) -> String {
        format!("{AUDIO_MIX_SINK_NAME}.monitor")
    }

    fn load(&mut self, args: &[&str]) -> Result<()> {
        let output = Command::new("pactl")
            .arg("load-module")
            .args(args)
            .output()
            .context("failed to run pactl")?;
        if !output.status.success() {
            bail!(
                "pactl load-module {} failed: {}",
                args[0],
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        // pactl prints the new module's index.
        let id = String::from_utf8_lossy(&output.stdout).trim().to_string();
        self.module_ids.push(id);
        Ok(())
    }
}

impl Drop for AudioMix {
    fn drop(&mut self) {
        // Loopbacks first, then the sink they feed.
        for id in self.module_ids.iter().rev() {
            let _ = Command::new("pactl").args(["unload-module", id]).status();
        }
    }
}

/// Unload any modules from an earlier mix that was never cleaned up.
fn unload_stale_modules() {
    let Ok(output) = Command::new("pactl")
        .args(["list", "short", "modules"])
        .output()
    else {
        return;
    };
    // Lines look like: "<id>\t<module name>\t<arguments>".
    let ids: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.contains(AUDIO_MIX_SINK_NAME))
        .filter_map(|line| line.split('\t').next().map(str::to_string))
        .collect();
    // Loopbacks were loaded after the sink, so unload newest first.
    for id in ids.iter().rev() {
        let _ = Command::new("pactl").args(["unload-module", id]).status();
    }
}
