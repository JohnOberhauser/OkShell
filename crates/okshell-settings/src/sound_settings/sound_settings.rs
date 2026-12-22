//! Sound page: the output and input device, apps, and sound card modes.
//!
//! Like the network page, this changes the system rather than OkShell's config.

use crate::rows::{clear, control_row, note_row};
use crate::settings_clamp::SettingsClamp;
use crate::sound_settings::app_row::AppRowModel;
use crate::sound_settings::controls::Choice;
use crate::sound_settings::device_group::DeviceGroupModel;
use okshell_common::watch;
use okshell_i18n::t;
use okshell_services::audio_devices::{AudioCard, AudioDirection, audio_cards, set_card_mode};
use okshell_services::audio_service;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::sync::Arc;
use tracing::{error, warn};
use wayle_audio::core::stream::AudioStream;

pub(crate) struct SoundSettingsModel {
    output: Controller<DeviceGroupModel>,
    input: Controller<DeviceGroupModel>,
    playing: Vec<(Arc<AudioStream>, Controller<AppRowModel>)>,
    recording: Vec<(Arc<AudioStream>, Controller<AppRowModel>)>,
    cards: Vec<AudioCard>,
    card_failed: bool,
}

#[derive(Debug)]
pub(crate) enum SoundSettingsInput {
    /// Nothing announces new modes, so they are read when the page shows and
    /// when devices change.
    ReadCards,
    ModeSelected {
        card: usize,
        mode: usize,
    },
}

#[derive(Debug)]
pub(crate) enum SoundSettingsCommandOutput {
    PlayingChanged,
    RecordingChanged,
    DevicesChanged,
    CardsRead(Vec<AudioCard>),
    ModeSet(bool),
}

#[relm4::component(pub)]
impl Component for SoundSettingsModel {
    type CommandOutput = SoundSettingsCommandOutput;
    type Input = SoundSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,
            connect_map => SoundSettingsInput::ReadCards,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "settings-page-title"],
                        set_label: &t!("sound-settings-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("sound-settings-output-section"),
                            set_halign: gtk::Align::Start,
                        },
                        model.output.widget().clone() {},
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("sound-settings-input-section"),
                            set_halign: gtk::Align::Start,
                        },
                        model.input.widget().clone() {},
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("sound-settings-playing-section"),
                            set_halign: gtk::Align::Start,
                        },
                        #[name = "playing_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                        #[watch]
                        set_visible: !model.recording.is_empty(),

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("sound-settings-recording-section"),
                            set_halign: gtk::Align::Start,
                        },
                        #[name = "recording_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                        #[watch]
                        set_visible: !model.cards.is_empty(),

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("sound-settings-modes-section"),
                            set_halign: gtk::Align::Start,
                        },
                        gtk::Label {
                            set_css_classes: &["label-small", "settings-error"],
                            set_label: &t!("sound-settings-mode-failed"),
                            set_halign: gtk::Align::Start,
                            #[watch]
                            set_visible: model.card_failed,
                        },
                        #[name = "card_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
                        },
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let audio = audio_service();
        watch!(sender, [audio.playback_streams.watch()], |out| {
            let _ = out.send(SoundSettingsCommandOutput::PlayingChanged);
        });
        watch!(sender, [audio.recording_streams.watch()], |out| {
            let _ = out.send(SoundSettingsCommandOutput::RecordingChanged);
        });
        watch!(
            sender,
            [audio.output_devices.watch(), audio.input_devices.watch()],
            |out| {
                let _ = out.send(SoundSettingsCommandOutput::DevicesChanged);
            }
        );

        let model = SoundSettingsModel {
            output: DeviceGroupModel::builder()
                .launch(AudioDirection::Output)
                .detach(),
            input: DeviceGroupModel::builder()
                .launch(AudioDirection::Input)
                .detach(),
            playing: Vec::new(),
            recording: Vec::new(),
            cards: Vec::new(),
            card_failed: false,
        };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            SoundSettingsInput::ReadCards => read_cards(&sender),
            SoundSettingsInput::ModeSelected { card, mode } => {
                self.card_failed = false;
                if let Some(card) = self.cards.get(card)
                    && let Some(mode) = card.modes.get(mode)
                {
                    let (card, mode) = (card.name.clone(), mode.name.clone());
                    sender.oneshot_command(async move {
                        let result = set_card_mode(&card, &mode).await;
                        if let Err(e) = &result {
                            error!(error = %e, "cannot change sound card mode");
                        }
                        SoundSettingsCommandOutput::ModeSet(result.is_ok())
                    });
                }
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            SoundSettingsCommandOutput::PlayingChanged => {
                let streams = audio_service().playback_streams.get();
                update_apps(
                    &widgets.playing_list,
                    &mut self.playing,
                    streams,
                    AudioDirection::Output,
                );
            }
            SoundSettingsCommandOutput::RecordingChanged => {
                let streams = audio_service().recording_streams.get();
                update_apps(
                    &widgets.recording_list,
                    &mut self.recording,
                    streams,
                    AudioDirection::Input,
                );
            }
            SoundSettingsCommandOutput::DevicesChanged => {
                if root.is_mapped() {
                    read_cards(&sender);
                }
            }
            SoundSettingsCommandOutput::CardsRead(cards) => {
                // Only when they changed, to not close an open dropdown.
                if cards != self.cards {
                    self.cards = cards;
                    self.show_cards(&widgets.card_list, &sender);
                }
            }
            SoundSettingsCommandOutput::ModeSet(worked) => {
                self.card_failed = !worked;
                if worked {
                    read_cards(&sender);
                } else {
                    // Put the dropdown back.
                    self.show_cards(&widgets.card_list, &sender);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl SoundSettingsModel {
    fn show_cards(&self, list: &gtk::Box, sender: &ComponentSender<Self>) {
        clear(list);
        for (i, card) in self.cards.iter().enumerate() {
            let sender = sender.clone();
            let mut choice = Choice::new(move |mode| {
                sender.input(SoundSettingsInput::ModeSelected { card: i, mode });
            });
            choice.set(
                card.modes.iter().map(|m| m.description.clone()).collect(),
                card.modes.iter().position(|m| m.name == card.active_mode),
            );
            list.append(&control_row(&card.description, &choice.widget));
        }
    }
}

fn read_cards(sender: &ComponentSender<SoundSettingsModel>) {
    sender.oneshot_command(async {
        SoundSettingsCommandOutput::CardsRead(audio_cards().await.unwrap_or_else(|e| {
            warn!(error = %e, "cannot read sound card modes");
            Vec::new()
        }))
    });
}

/// Keeps the rows of streams that are still there, so that a slider being
/// dragged isn't replaced when another app starts.
fn update_apps(
    list: &gtk::Box,
    rows: &mut Vec<(Arc<AudioStream>, Controller<AppRowModel>)>,
    mut streams: Vec<Arc<AudioStream>>,
    direction: AudioDirection,
) {
    streams.retain(|stream| is_app(stream));
    streams.sort_by_key(|stream| stream.key.index);

    rows.retain(|(stream, _)| streams.iter().any(|s| Arc::ptr_eq(s, stream)));
    for stream in streams {
        if !rows.iter().any(|(s, _)| Arc::ptr_eq(s, &stream)) {
            let row = AppRowModel::builder()
                .launch((stream.clone(), direction))
                .detach();
            rows.push((stream, row));
        }
    }

    clear(list);
    for (_, row) in rows.iter() {
        list.append(row.widget());
    }
    if rows.is_empty() {
        list.append(&note_row(&t!("sound-settings-nothing-playing")));
    }
}

/// Leaves out what isn't an app to the user: OkShell's own sounds, visualizers
/// and others that record what an output plays rather than a microphone, and
/// speech-dispatcher's placeholder for when no voice is installed.
fn is_app(stream: &AudioStream) -> bool {
    const NO_VOICE: &str = "speech-dispatcher-dummy";
    let names = [stream.application_name.get(), Some(stream.name.get())];
    if names.iter().flatten().any(|name| name == NO_VOICE) {
        return false;
    }

    let records_output = || {
        // How PipeWire apps ask for it, like cava in the bar.
        let properties = stream.properties.get();
        if properties
            .get("stream.capture.sink")
            .is_some_and(|v| v == "true")
        {
            return true;
        }
        let index = stream.device_index.get();
        let inputs = audio_service().input_devices.get();
        inputs
            .iter()
            .any(|device| device.key.index == index && device.is_monitor.get())
    };
    let recording = stream.key.stream_type == wayle_audio::types::stream::StreamType::Record;
    stream.pid.get() != Some(std::process::id()) && !(recording && records_output())
}
