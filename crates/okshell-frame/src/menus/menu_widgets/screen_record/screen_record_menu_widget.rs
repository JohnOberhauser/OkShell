use crate::common_widgets::big_button::BigButton;
use crate::common_widgets::option_list::{OptionsListInput, OptionsListOutput};
use crate::common_widgets::revealer_row::revealer_row::{
    RevealerRowInit, RevealerRowInput, RevealerRowModel,
};
use crate::common_widgets::revealer_row::revealer_row_label::RevealerRowLabelInput::SetLabel;
use crate::common_widgets::revealer_row::revealer_row_label::{
    RevealerRowLabelInit, RevealerRowLabelModel,
};
use crate::menus::menu_widgets::screen_record::audio_option::{
    AudioKind, AudioOption, AudioOptionsList, audio_options, get_audio_option_icon_name,
    get_audio_option_label,
};
use crate::menus::menu_widgets::screen_record::format_option::{
    FormatOption, FormatOptionsList, format_icon_name, format_row_label,
};
use crate::menus::menu_widgets::screen_record::recording_service::{
    RecordingState, RecordingStateStoreFields, recording_state,
};
use crate::menus::menu_widgets::screenshot::delay_option::{
    DelayOption, DelayOptionsList, delay_options,
};
use okshell_common::scoped_effects::EffectScope;
use okshell_common::watch;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_i18n::t;
use okshell_screenshot::record::{RecordHandle, RecordResult};
use okshell_screenshot::{CaptureArea, RecordFormat, ScreenRecordRequest};
use okshell_services::{audio_service, compositor_service};
use okshell_utils::notifications::show_file_saved_notification;
use reactive_graph::traits::{Get, GetUntracked};
use reactive_stores::Patch;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk,
    gtk::glib::{self, SourceId},
};
use std::sync::Arc;
use std::time::Duration;
use wayle_audio::core::device::input::InputDevice;

pub(crate) struct ScreenRecordMenuWidgetModel {
    delay: u32,
    delay_row: Controller<RevealerRowModel<RevealerRowLabelModel, DelayOptionsList>>,
    format: RecordFormat,
    format_row: Controller<RevealerRowModel<RevealerRowLabelModel, FormatOptionsList>>,
    speaker_row: Controller<RevealerRowModel<RevealerRowLabelModel, AudioOptionsList>>,
    selected_speakers: AudioOption,
    mic_row: Controller<RevealerRowModel<RevealerRowLabelModel, AudioOptionsList>>,
    selected_mic: AudioOption,
    recording_handle: Option<RecordHandle>,
    /// Elapsed recording time, e.g. "01:23", or the time left during the start delay.
    elapsed_text: String,
    phase: RecordPhase,
    elapsed_timer: Option<SourceId>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ScreenRecordMenuWidgetInput {
    DelaySelected(DelayOption),
    FormatSelected(FormatOption),
    AudioOptionSelected(AudioOption),
    AllClicked,
    MonitorClicked,
    WindowClicked,
    AreaClicked,
    StopClicked,
    RecordingHandleChanged(Option<RecordHandle>),
    RecordingStopped(RecordResult),
    ElapsedTick,
}

#[derive(Debug)]
pub(crate) enum ScreenRecordMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct ScreenRecordMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum ScreenRecordMenuWidgetCommandOutput {
    AudioDevicesChanges(Vec<Arc<InputDevice>>),
}

#[relm4::component(pub)]
impl Component for ScreenRecordMenuWidgetModel {
    type CommandOutput = ScreenRecordMenuWidgetCommandOutput;
    type Input = ScreenRecordMenuWidgetInput;
    type Output = ScreenRecordMenuWidgetOutput;
    type Init = ScreenRecordMenuWidgetInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["screen-recording-menu-widget", "border-surface", "padding-md"],
            set_hexpand: false,
            set_orientation: gtk::Orientation::Vertical,

            gtk::Label {
                add_css_class: "label-large-bold",
                set_label: &t!("screen-record-title"),
                set_margin_bottom: 8,
            },

            model.delay_row.widget().clone() {},
            model.format_row.widget().clone() {},
            model.speaker_row.widget().clone() {},
            model.mic_row.widget().clone() {},

            gtk::Box {
                add_css_class: "big-button-row",
                set_margin_top: 8,
                set_orientation: gtk::Orientation::Horizontal,
                set_homogeneous: true,
                set_hexpand: true,
                set_spacing: 8,

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.recording_handle.is_none(),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenRecordMenuWidgetInput::AllClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-all-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-all"),
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.recording_handle.is_none(),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenRecordMenuWidgetInput::MonitorClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-monitor-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-monitor"),
                    },
                },

                #[template]
                BigButton {
                    set_visible: compositor_service().capabilities().window_geometry,
                    #[watch]
                    set_sensitive: model.recording_handle.is_none(),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenRecordMenuWidgetInput::WindowClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-window-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-window"),
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_sensitive: model.recording_handle.is_none(),
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenRecordMenuWidgetInput::AreaClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-area-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-area"),
                    },
                },
            },

            gtk::Box {
                add_css_class: "screen-recording-menu-indicator-box",
                set_orientation: gtk::Orientation::Vertical,
                set_margin_top: 24,
                #[watch]
                set_visible: model.recording_handle.is_some(),

                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,

                    gtk::Image {
                        add_css_class: "screen-recording-menu-indicator-image",
                        set_icon_name: Some("record-symbolic"),
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_margin_start: 12,
                        set_hexpand: true,
                        set_xalign: 0.0,
                        #[watch]
                        set_label: &match model.phase {
                            RecordPhase::Waiting => t!("screen-record-starting-in"),
                            RecordPhase::Recording => t!("screen-record-recording-screen"),
                            RecordPhase::Saving => t!("screen-record-saving"),
                        },
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        #[watch]
                        set_label: &model.elapsed_text,
                    },
                },

                #[name = "stop_button"]
                gtk::Button {
                    add_css_class: "ok-button-primary",
                    set_margin_top: 12,
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_sensitive: model.phase != RecordPhase::Saving,
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenRecordMenuWidgetInput::StopClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        set_label: &t!("screen-record-stop"),
                    },
                }
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_default_output_watcher(&sender);

        let delay_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: t!("screenshot-menu-delay", seconds = 0),
            })
            .detach();

        let delay_row_revealed_content = DelayOptionsList::builder()
            .launch(delay_options())
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => ScreenRecordMenuWidgetInput::DelaySelected(opt),
            });

        let delay_row = RevealerRowModel::<RevealerRowLabelModel, DelayOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: "stopwatch-symbolic".into(),
                action_button_sensitive: false,
                always_revealed: false,
                content: delay_row_content,
                revealed_content: delay_row_revealed_content,
            })
            .detach();

        let format_row_content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: format_row_label(RecordFormat::Mp4),
            })
            .detach();

        let format_row_revealed_content = FormatOptionsList::builder()
            .launch(vec![
                FormatOption {
                    value: RecordFormat::Mp4,
                },
                FormatOption {
                    value: RecordFormat::Gif,
                },
            ])
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => {
                    ScreenRecordMenuWidgetInput::FormatSelected(opt)
                }
            });

        let format_row = RevealerRowModel::<RevealerRowLabelModel, FormatOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: format_icon_name(RecordFormat::Mp4),
                action_button_sensitive: false,
                always_revealed: false,
                content: format_row_content,
                revealed_content: format_row_revealed_content,
            })
            .detach();

        let speaker_row = Self::build_audio_row(AudioKind::Speakers, &sender);
        let mic_row = Self::build_audio_row(AudioKind::Microphone, &sender);

        let mut effects = EffectScope::new();

        let recording = recording_state();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let recording_state = recording.clone();
            let handle = recording_state.handle().get();
            sender_clone.input(ScreenRecordMenuWidgetInput::RecordingHandleChanged(handle));
        });

        let recording_handle = recording.clone().handle().get_untracked();

        let model = ScreenRecordMenuWidgetModel {
            delay: 0,
            delay_row,
            format: RecordFormat::Mp4,
            format_row,
            speaker_row,
            selected_speakers: AudioOption::off(AudioKind::Speakers),
            mic_row,
            selected_mic: AudioOption::off(AudioKind::Microphone),
            recording_handle,
            elapsed_text: String::new(),
            phase: RecordPhase::Recording,
            elapsed_timer: None,
            _effects: effects,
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
        let sender_clone = sender.clone();
        match message {
            ScreenRecordMenuWidgetInput::DelaySelected(opt) => {
                self.delay = opt.value;
                self.delay_row
                    .model()
                    .content
                    .emit(SetLabel(t!("screenshot-menu-delay", seconds = opt.value)));
                self.delay_row.emit(RevealerRowInput::SetRevealed(false));
            }
            ScreenRecordMenuWidgetInput::FormatSelected(opt) => {
                self.format = opt.value;
                self.format_row
                    .model()
                    .content
                    .emit(SetLabel(format_row_label(opt.value)));
                self.format_row
                    .emit(RevealerRowInput::UpdateActionIconName(format_icon_name(
                        opt.value,
                    )));
                self.format_row.emit(RevealerRowInput::SetRevealed(false));
                // GIFs have no sound.
                let has_audio = opt.value != RecordFormat::Gif;
                self.speaker_row.widget().set_sensitive(has_audio);
                self.mic_row.widget().set_sensitive(has_audio);
            }
            ScreenRecordMenuWidgetInput::AudioOptionSelected(opt) => {
                let row = match opt.kind {
                    AudioKind::Speakers => &self.speaker_row,
                    AudioKind::Microphone => &self.mic_row,
                };
                row.model()
                    .content
                    .emit(SetLabel(get_audio_option_label(&opt)));
                row.emit(RevealerRowInput::UpdateActionIconName(
                    get_audio_option_icon_name(&opt),
                ));
                row.emit(RevealerRowInput::SetRevealed(false));
                match opt.kind {
                    AudioKind::Speakers => self.selected_speakers = opt,
                    AudioKind::Microphone => self.selected_mic = opt,
                }
            }
            ScreenRecordMenuWidgetInput::AllClicked => self.start_record(CaptureArea::All, sender),
            ScreenRecordMenuWidgetInput::WindowClicked => {
                self.start_record(CaptureArea::SelectWindow, sender)
            }
            ScreenRecordMenuWidgetInput::MonitorClicked => {
                self.start_record(CaptureArea::SelectMonitor, sender)
            }
            ScreenRecordMenuWidgetInput::AreaClicked => {
                self.start_record(CaptureArea::SelectRegion, sender)
            }
            ScreenRecordMenuWidgetInput::StopClicked => {
                if let Some(handle) = &self.recording_handle {
                    handle.stop();
                }
            }
            ScreenRecordMenuWidgetInput::RecordingHandleChanged(handle) => {
                self.recording_handle = handle;
                self.sync_elapsed_timer(&sender);
            }
            ScreenRecordMenuWidgetInput::ElapsedTick => {
                self.refresh_elapsed_text();
            }
            ScreenRecordMenuWidgetInput::RecordingStopped(result) => {
                recording_state().patch(RecordingState { handle: None });
                if let Some(path) = result.saved_path {
                    show_file_saved_notification(t!("screen-record-saved"), path);
                }
            }
        }

        self.update_view(widgets, sender_clone);
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ScreenRecordMenuWidgetCommandOutput::AudioDevicesChanges(devices) => {
                for (row, kind) in [
                    (&self.speaker_row, AudioKind::Speakers),
                    (&self.mic_row, AudioKind::Microphone),
                ] {
                    row.model()
                        .revealed_content
                        .emit(OptionsListInput::SetOptions(audio_options(kind, &devices)));
                }
            }
        }
    }
}

impl ScreenRecordMenuWidgetModel {
    /// A row for choosing the speaker (what's playing) or microphone source, starting "off".
    fn build_audio_row(
        kind: AudioKind,
        sender: &ComponentSender<Self>,
    ) -> Controller<RevealerRowModel<RevealerRowLabelModel, AudioOptionsList>> {
        let off = AudioOption::off(kind);
        let content = RevealerRowLabelModel::builder()
            .launch(RevealerRowLabelInit {
                label: get_audio_option_label(&off),
            })
            .detach();
        let revealed_content = AudioOptionsList::builder()
            .launch(vec![off.clone()])
            .forward(sender.input_sender(), |msg| match msg {
                OptionsListOutput::Selected(opt) => {
                    ScreenRecordMenuWidgetInput::AudioOptionSelected(opt)
                }
            });
        RevealerRowModel::<RevealerRowLabelModel, AudioOptionsList>::builder()
            .launch(RevealerRowInit {
                icon_name: get_audio_option_icon_name(&off),
                action_button_sensitive: false,
                always_revealed: false,
                content,
                revealed_content,
            })
            .detach()
    }

    /// Run the elapsed-time timer while recording (or counting down); stop it otherwise.
    fn sync_elapsed_timer(&mut self, sender: &ComponentSender<Self>) {
        self.refresh_elapsed_text();
        match (&self.recording_handle, &self.elapsed_timer) {
            (Some(_), None) => {
                let input = sender.input_sender().clone();
                // Tick faster than once a second so the countdown-to-recording
                // switch and the seconds both change close to on time.
                let id = glib::timeout_add_local(Duration::from_millis(250), move || {
                    if input.send(ScreenRecordMenuWidgetInput::ElapsedTick).is_ok() {
                        glib::ControlFlow::Continue
                    } else {
                        glib::ControlFlow::Break
                    }
                });
                self.elapsed_timer = Some(id);
            }
            (None, Some(_)) => {
                if let Some(id) = self.elapsed_timer.take() {
                    id.remove();
                }
            }
            _ => {}
        }
    }

    fn refresh_elapsed_text(&mut self) {
        let Some(handle) = &self.recording_handle else {
            self.phase = RecordPhase::Recording;
            self.elapsed_text.clear();
            return;
        };
        let remaining = handle.time_until_start();
        (self.phase, self.elapsed_text) = if handle.is_stopping() {
            // Finishing up (e.g. converting to GIF); the time no longer means anything.
            (RecordPhase::Saving, String::new())
        } else if !remaining.is_zero() {
            // Round up, so a 3 second delay shows 00:03, 00:02, 00:01 and never 00:00.
            let secs = remaining.as_secs_f64().ceil() as u64;
            (
                RecordPhase::Waiting,
                format_elapsed(Duration::from_secs(secs)),
            )
        } else {
            (RecordPhase::Recording, format_elapsed(handle.elapsed()))
        };
    }

    fn spawn_default_output_watcher(sender: &ComponentSender<Self>) {
        let audio = audio_service();
        let input_devices = audio.input_devices.clone();

        watch!(sender, [input_devices.watch()], |out| {
            let _ = out.send(ScreenRecordMenuWidgetCommandOutput::AudioDevicesChanges(
                input_devices.get(),
            ));
        });
    }

    fn start_record(&self, area: CaptureArea, sender: ComponentSender<Self>) {
        if self.recording_handle.is_some() {
            return;
        }
        let _ = sender.output(ScreenRecordMenuWidgetOutput::CloseMenu);
        // One source is recorded directly; both are mixed into one track.
        let audio: Vec<String> = [&self.selected_mic, &self.selected_speakers]
            .into_iter()
            .filter_map(|opt| opt.value.as_ref().map(|device| device.name.get()))
            .collect();
        let sender_clone = sender.clone();
        let mut delay = Duration::from_secs(self.delay as u64);
        if matches!(area, CaptureArea::All) {
            // No selection overlay on this path, so give the menu time to close first.
            delay = delay.max(Duration::from_millis(500));
        }
        okshell_screenshot::record_screen(
            ScreenRecordRequest {
                area,
                audio,
                format: self.format,
                // Read at start time so a changed setting applies immediately.
                save_dir: config_manager()
                    .config()
                    .general()
                    .get_untracked()
                    .screen_recording_dir(),
            },
            delay,
            move |handle_result| match handle_result {
                Ok(handle) => {
                    recording_state().patch(RecordingState {
                        handle: Some(handle),
                    });
                }
                Err(e) => eprintln!("Failed to start recording: {e}"),
            },
            move |done_result| match done_result {
                Ok(result) => {
                    sender_clone.input(ScreenRecordMenuWidgetInput::RecordingStopped(result))
                }
                Err(e) => eprintln!("Recording failed: {e}"),
            },
        );
    }
}

impl Drop for ScreenRecordMenuWidgetModel {
    fn drop(&mut self) {
        if let Some(id) = self.elapsed_timer.take() {
            id.remove();
        }
    }
}

/// What the recording indicator shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecordPhase {
    /// Counting down the start delay.
    Waiting,
    Recording,
    /// Stop was pressed; the file is being finalised (e.g. converted to GIF).
    Saving,
}

/// "MM:SS", or "H:MM:SS" once past an hour.
fn format_elapsed(elapsed: Duration) -> String {
    let total = elapsed.as_secs();
    let (hours, minutes, seconds) = (total / 3600, (total / 60) % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::format_elapsed;
    use std::time::Duration;

    #[test]
    fn formats_elapsed_time() {
        assert_eq!(format_elapsed(Duration::from_secs(0)), "00:00");
        assert_eq!(format_elapsed(Duration::from_millis(83_900)), "01:23");
        assert_eq!(format_elapsed(Duration::from_secs(3599)), "59:59");
        assert_eq!(format_elapsed(Duration::from_secs(3600)), "1:00:00");
        assert_eq!(format_elapsed(Duration::from_secs(36_061)), "10:01:01");
    }
}
