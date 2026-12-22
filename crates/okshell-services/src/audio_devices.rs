//! Volume levels that keep the balance, one type for both kinds of audio
//! device, and the modes of sound cards.

use crate::audio_service;
use anyhow::{Context, bail};
use futures::StreamExt;
use futures::stream::{BoxStream, select_all};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::process::Command;
use wayle_audio::Error;
use wayle_audio::core::device::input::InputDevice;
use wayle_audio::core::device::output::OutputDevice;
use wayle_audio::types::device::{DeviceKey, DevicePort};
use wayle_audio::types::format::{ChannelMap, ChannelPosition};
use wayle_audio::volume::types::Volume;

/// Turning the volume down to exactly 0 would lose the balance, so channels
/// that differ stop here. It can't be heard, and shows as 0%.
const SILENT: f64 = 0.002;

/// The volume as one number: its loudest channel, so that 1.0 is as loud as
/// it gets without boosting, whatever the balance.
pub fn volume_level(volume: &Volume) -> f64 {
    volume.as_slice().iter().copied().fold(0.0, f64::max)
}

/// `volume` changed to `level`, keeping the balance between its channels.
pub fn with_level(volume: &Volume, level: f64) -> Volume {
    let channels = volume.as_slice();
    let current = volume_level(volume);
    if channels.is_empty() {
        return Volume::stereo(level, level);
    }
    if channels.iter().all(|c| *c == current) {
        return Volume::new(vec![level; channels.len()]);
    }
    let scale = level.max(SILENT) / current;
    Volume::new(channels.iter().map(|c| c * scale).collect())
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

fn side(position: ChannelPosition) -> Option<Side> {
    use ChannelPosition::*;
    match position {
        FrontLeft | RearLeft | SideLeft | FrontLeftOfCenter | TopFrontLeft | TopRearLeft => {
            Some(Side::Left)
        }
        FrontRight | RearRight | SideRight | FrontRightOfCenter | TopFrontRight | TopRearRight => {
            Some(Side::Right)
        }
        _ => None,
    }
}

/// From -1.0 (only left) to 1.0 (only right), or `None` without two sides.
fn balance(volume: &Volume, map: &ChannelMap) -> Option<f64> {
    let loudest = |wanted| {
        let channels = volume.as_slice().iter().zip(&map.positions);
        channels
            .filter(|(_, position)| side(**position) == Some(wanted))
            .map(|(level, _)| *level)
            .reduce(f64::max)
    };
    let (left, right) = (loudest(Side::Left)?, loudest(Side::Right)?);
    Some(if left == right {
        0.0
    } else if left > right {
        right / left - 1.0
    } else {
        1.0 - left / right
    })
}

fn with_balance(volume: &Volume, map: &ChannelMap, balance: f64) -> Volume {
    let level = volume_level(volume).max(SILENT);
    let channels = volume.as_slice().iter().enumerate();
    Volume::new(
        channels
            .map(
                |(i, current)| match map.positions.get(i).copied().and_then(side) {
                    Some(Side::Left) => level * (1.0 - balance).clamp(0.0, 1.0),
                    Some(Side::Right) => level * (1.0 + balance).clamp(0.0, 1.0),
                    None => *current,
                },
            )
            .collect(),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioDirection {
    Output,
    Input,
}

impl AudioDirection {
    pub fn devices(self) -> Vec<AudioDevice> {
        let audio = audio_service();
        let mut devices: Vec<_> = match self {
            Self::Output => {
                let devices = audio.output_devices.get().into_iter();
                devices.map(AudioDevice::Output).collect()
            }
            // Every output also has an input that records what it plays.
            Self::Input => {
                let devices = audio.input_devices.get().into_iter();
                let real = devices.filter(|device| !device.is_monitor.get());
                real.map(AudioDevice::Input).collect()
            }
        };
        devices.sort_by_key(|device| (device.description().to_lowercase(), device.key().index));
        devices
    }

    pub fn default_device(self) -> Option<AudioDevice> {
        let audio = audio_service();
        match self {
            Self::Output => audio.default_output.get().map(AudioDevice::Output),
            Self::Input => audio.default_input.get().map(AudioDevice::Input),
        }
    }

    /// Changes to the list of devices or which one is the default.
    pub fn changes(self) -> BoxStream<'static, ()> {
        let audio = audio_service();
        match self {
            Self::Output => select_all([
                audio.output_devices.watch().map(|_| ()).boxed(),
                audio.default_output.watch().map(|_| ()).boxed(),
            ]),
            Self::Input => select_all([
                audio.input_devices.watch().map(|_| ()).boxed(),
                audio.default_input.watch().map(|_| ()).boxed(),
            ]),
        }
        .boxed()
    }
}

/// An output or input device.
#[derive(Debug, Clone)]
pub enum AudioDevice {
    Output(Arc<OutputDevice>),
    Input(Arc<InputDevice>),
}

/// Runs the same code for either kind of device.
macro_rules! either {
    ($self:expr, $device:ident => $body:expr) => {
        match $self {
            AudioDevice::Output($device) => $body,
            AudioDevice::Input($device) => $body,
        }
    };
}

impl AudioDevice {
    pub fn key(&self) -> DeviceKey {
        either!(self, d => d.key)
    }

    pub fn description(&self) -> String {
        either!(self, d => d.description.get())
    }

    pub fn muted(&self) -> bool {
        either!(self, d => d.muted.get())
    }

    pub fn level(&self) -> f64 {
        either!(self, d => volume_level(&d.volume.get()))
    }

    /// From -1.0 (only left) to 1.0 (only right), or `None` without two sides.
    pub fn balance(&self) -> Option<f64> {
        either!(self, d => balance(&d.volume.get(), &d.channel_map.get()))
    }

    /// The connectors that can be used now, and the one in use.
    pub fn ports(&self) -> (Vec<DevicePort>, Option<String>) {
        let (mut ports, active) = either!(self, d => (d.ports.get(), d.active_port.get()));
        ports.retain(|port| port.available || Some(&port.name) == active.as_ref());
        (ports, active)
    }

    pub async fn set_level(&self, level: f64) -> Result<(), Error> {
        either!(self, d => d.set_volume(with_level(&d.volume.get(), level)).await)
    }

    pub async fn set_balance(&self, balance: f64) -> Result<(), Error> {
        either!(self, d => {
            d.set_volume(with_balance(&d.volume.get(), &d.channel_map.get(), balance)).await
        })
    }

    pub async fn set_mute(&self, muted: bool) -> Result<(), Error> {
        either!(self, d => d.set_mute(muted).await)
    }

    pub async fn set_port(&self, port: String) -> Result<(), Error> {
        either!(self, d => d.set_port(port).await)
    }

    pub async fn set_as_default(&self) -> Result<(), Error> {
        either!(self, d => d.set_as_default().await)
    }

    /// Changes to anything above.
    pub fn changes(&self) -> BoxStream<'static, ()> {
        either!(self, d => select_all([
            d.description.watch().map(|_| ()).boxed(),
            d.volume.watch().map(|_| ()).boxed(),
            d.muted.watch().map(|_| ()).boxed(),
            d.ports.watch().map(|_| ()).boxed(),
            d.active_port.watch().map(|_| ()).boxed(),
        ]))
        .boxed()
    }
}

/// A sound card or Bluetooth headset, and the modes it can be in. The mode
/// decides which devices it has, e.g. speakers, HDMI, or headset with mic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioCard {
    pub name: String,
    pub description: String,
    pub modes: Vec<CardMode>,
    pub active_mode: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardMode {
    pub name: String,
    pub description: String,
}

/// The cards with modes to choose from. wayle-audio doesn't have these, so
/// this asks pactl, which comes with libpulse.
pub async fn audio_cards() -> anyhow::Result<Vec<AudioCard>> {
    let output = Command::new("pactl")
        .args(["--format=json", "list", "cards"])
        .output()
        .await
        .context("cannot run pactl")?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    parse_cards(&String::from_utf8_lossy(&output.stdout))
}

pub async fn set_card_mode(card: &str, mode: &str) -> anyhow::Result<()> {
    let output = Command::new("pactl")
        .args(["set-card-profile", card, mode])
        .output()
        .await
        .context("cannot run pactl")?;
    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(())
}

fn parse_cards(json: &str) -> anyhow::Result<Vec<AudioCard>> {
    #[derive(Deserialize)]
    struct Card {
        name: String,
        #[serde(default)]
        properties: HashMap<String, serde_json::Value>,
        #[serde(default)]
        profiles: HashMap<String, Profile>,
        active_profile: Option<String>,
    }
    #[derive(Deserialize)]
    struct Profile {
        description: String,
        #[serde(default)]
        priority: u32,
        #[serde(default = "available")]
        available: bool,
    }
    fn available() -> bool {
        true
    }

    let cards: Vec<Card> = serde_json::from_str(json).context("cannot read pactl's output")?;
    let mut cards: Vec<_> = cards
        .into_iter()
        .map(|card| {
            let active_mode = card.active_profile.unwrap_or_default();
            let mut profiles: Vec<_> = card
                .profiles
                .into_iter()
                .filter(|(name, profile)| profile.available || *name == active_mode)
                .collect();
            // Best first, which puts "off" last.
            profiles.sort_by(|(a_name, a), (b_name, b)| {
                (b.priority.cmp(&a.priority)).then_with(|| a_name.cmp(b_name))
            });
            let description = card.properties.get("device.description");
            AudioCard {
                description: description
                    .and_then(|value| value.as_str())
                    .unwrap_or(&card.name)
                    .to_string(),
                name: card.name,
                modes: profiles
                    .into_iter()
                    .map(|(name, profile)| CardMode {
                        name,
                        description: profile.description,
                    })
                    .collect(),
                active_mode,
            }
        })
        .filter(|card| card.modes.len() > 1)
        .collect();
    cards.sort_by(|a, b| (&a.description, &a.name).cmp(&(&b.description, &b.name)));
    Ok(cards)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stereo() -> ChannelMap {
        ChannelMap {
            channels: 2,
            positions: vec![ChannelPosition::FrontLeft, ChannelPosition::FrontRight],
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn level_keeps_balance() {
        let louder = with_level(&Volume::stereo(0.2, 0.4), 1.0);
        assert!(close(louder.as_slice()[0], 0.5) && close(louder.as_slice()[1], 1.0));

        // Also through silence.
        let silent = with_level(&Volume::stereo(0.0, 0.8), 0.0);
        assert!(volume_level(&silent) < 0.005);
        let back = with_level(&silent, 0.6);
        assert!(back.as_slice()[0] == 0.0 && close(back.as_slice()[1], 0.6));
    }

    #[test]
    fn even_level_reaches_zero() {
        let silent = with_level(&Volume::stereo(0.5, 0.5), 0.0);
        assert_eq!(silent.as_slice(), [0.0, 0.0]);
        assert_eq!(with_level(&silent, 0.3).as_slice(), [0.3, 0.3]);
        assert_eq!(with_level(&Volume::mono(0.5), 0.3).as_slice(), [0.3]);
    }

    #[test]
    fn balance_round_trips() {
        let mut volume = Volume::stereo(0.8, 0.8);
        for wanted in [-1.0, -0.25, 0.5, 1.0, 0.0] {
            volume = with_balance(&volume, &stereo(), wanted);
            assert!(
                close(balance(&volume, &stereo()).unwrap(), wanted),
                "{wanted}"
            );
            assert!(close(volume_level(&volume), 0.8), "{wanted}");
        }
    }

    #[test]
    fn balance_needs_two_sides() {
        let map = ChannelMap {
            channels: 1,
            positions: vec![ChannelPosition::Mono],
        };
        assert_eq!(balance(&Volume::mono(0.5), &map), None);
    }

    #[test]
    fn cards_are_parsed() {
        let json = r#"[
            {"index": 1, "name": "alsa_card.one", "properties": {"device.description": "Built-in"},
             "profiles": {
                "off": {"description": "Off", "sinks": 0, "sources": 0, "priority": 0, "available": true},
                "hdmi": {"description": "HDMI", "sinks": 1, "sources": 0, "priority": 90, "available": false},
                "duplex": {"description": "Speakers + mic", "sinks": 1, "sources": 1, "priority": 50, "available": true}},
             "active_profile": "duplex"},
            {"index": 2, "name": "only.off", "properties": {},
             "profiles": {"off": {"description": "Off", "priority": 0}}, "active_profile": "off"}
        ]"#;
        let cards = parse_cards(json).unwrap();
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].description, "Built-in");
        assert_eq!(cards[0].active_mode, "duplex");
        let modes: Vec<_> = cards[0].modes.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(modes, ["duplex", "off"]);
        assert!(parse_cards("oops").is_err());
    }
}
