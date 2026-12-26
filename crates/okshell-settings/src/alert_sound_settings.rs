//! Alert sounds page: which sounds OkShell plays, and from which files.

use crate::general_settings::display_path;
use crate::rows::{control_row, dim_label, title_label};
use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::sounds::{SoundKind, Sounds};
use okshell_i18n::t;
use okshell_sounds::check_sound_file;
use reactive_graph::traits::Get;
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::path::PathBuf;
use tracing::warn;

pub(crate) struct AlertSoundSettingsModel {
    all: SoundSwitch,
    rows: Vec<SoundRow>,
    file_failed: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum AlertSoundSettingsInput {
    AllToggled(bool),
    Toggled(SoundKind, bool),
    ChangeFileClicked(SoundKind),
    FileChosen(SoundKind, PathBuf),
    ResetFileClicked(SoundKind),
    SoundsEffect(Sounds),
}

#[relm4::component(pub)]
impl Component for AlertSoundSettingsModel {
    type CommandOutput = ();
    type Input = AlertSoundSettingsInput;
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

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "settings-page-title"],
                        set_label: &t!("alert-sounds-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-error"],
                        set_label: &t!("alert-sounds-file-failed"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        #[watch]
                        set_visible: model.file_failed,
                    },

                    #[name = "all_group"]
                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                    },

                    #[name = "list"]
                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();
        let effect_sender = sender.clone();
        effects.push(move |_| {
            let sounds = config_manager().config().sounds().get();
            effect_sender.input(AlertSoundSettingsInput::SoundsEffect(sounds));
        });

        let all_sender = sender.clone();
        let model = AlertSoundSettingsModel {
            all: SoundSwitch::new(move |on| {
                all_sender.input(AlertSoundSettingsInput::AllToggled(on))
            }),
            rows: SoundKind::all()
                .iter()
                .map(|kind| SoundRow::new(*kind, &sender))
                .collect(),
            file_failed: false,
            _effects: effects,
        };
        let widgets = view_output!();

        widgets
            .all_group
            .append(&control_row(&t!("alert-sounds-enabled"), &model.all.widget));
        for row in &model.rows {
            widgets.list.append(&row.widget);
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match message {
            AlertSoundSettingsInput::AllToggled(enabled) => {
                config_manager().update_config(|config| config.sounds.enabled = enabled);
            }
            AlertSoundSettingsInput::Toggled(kind, enabled) => {
                config_manager()
                    .update_config(|config| config.sounds.sound_mut(kind).enabled = enabled);
            }
            AlertSoundSettingsInput::ChangeFileClicked(kind) => {
                self.file_failed = false;
                choose_file(kind, root, &sender);
            }
            AlertSoundSettingsInput::FileChosen(kind, path) => match check_sound_file(&path) {
                Ok(()) => {
                    let file = Some(path.to_string_lossy().to_string());
                    config_manager()
                        .update_config(|config| config.sounds.sound_mut(kind).file = file);
                }
                Err(e) => {
                    warn!("Cannot use {} as a sound: {e}", path.display());
                    self.file_failed = true;
                }
            },
            AlertSoundSettingsInput::ResetFileClicked(kind) => {
                self.file_failed = false;
                config_manager().update_config(|config| config.sounds.sound_mut(kind).file = None);
            }
            AlertSoundSettingsInput::SoundsEffect(sounds) => {
                self.all.set(sounds.enabled);
                for row in &self.rows {
                    row.show(&sounds);
                }
            }
        }
    }
}

/// A switch that only reports changes made by the user.
struct SoundSwitch {
    widget: gtk::Switch,
    handler: glib::SignalHandlerId,
}

impl SoundSwitch {
    fn new(on_toggled: impl Fn(bool) + 'static) -> Self {
        let widget = gtk::Switch::new();
        widget.set_valign(gtk::Align::Center);
        let handler = widget.connect_active_notify(move |s| on_toggled(s.is_active()));
        Self { widget, handler }
    }

    fn set(&self, active: bool) {
        self.widget.block_signal(&self.handler);
        self.widget.set_active(active);
        self.widget.unblock_signal(&self.handler);
    }
}

/// A sound's name and file, with buttons to change the file and a switch.
struct SoundRow {
    kind: SoundKind,
    widget: gtk::Box,
    file: gtk::Label,
    reset: gtk::Button,
    switch: SoundSwitch,
}

impl SoundRow {
    fn new(kind: SoundKind, sender: &ComponentSender<AlertSoundSettingsModel>) -> Self {
        let file = dim_label("");
        file.set_halign(gtk::Align::Start);
        file.set_xalign(0.0);
        file.set_ellipsize(gtk::pango::EllipsizeMode::Middle);

        let labels = gtk::Box::new(gtk::Orientation::Vertical, 0);
        labels.set_hexpand(true);
        labels.set_valign(gtk::Align::Center);
        labels.append(&title_label(&kind_label(kind)));
        labels.append(&file);

        let button = |label: String, input: fn(SoundKind) -> AlertSoundSettingsInput| {
            let button = gtk::Button::with_label(&label);
            button.set_css_classes(&["label-medium", "ok-button-surface-container-low"]);
            button.set_valign(gtk::Align::Center);
            let sender = sender.clone();
            button.connect_clicked(move |_| sender.input(input(kind)));
            button
        };
        let reset = button(
            t!("common-reset"),
            AlertSoundSettingsInput::ResetFileClicked,
        );
        let change = button(
            t!("common-change"),
            AlertSoundSettingsInput::ChangeFileClicked,
        );

        let switch_sender = sender.clone();
        let switch = SoundSwitch::new(move |on| {
            switch_sender.input(AlertSoundSettingsInput::Toggled(kind, on));
        });

        let widget = gtk::Box::new(gtk::Orientation::Horizontal, 16);
        widget.add_css_class("settings-row");
        widget.append(&labels);
        widget.append(&reset);
        widget.append(&change);
        widget.append(&switch.widget);

        Self {
            kind,
            widget,
            file,
            reset,
            switch,
        }
    }

    fn show(&self, sounds: &Sounds) {
        let sound = sounds.sound(self.kind);
        let path = sound.path();
        self.reset.set_visible(path.is_some());
        self.file.set_label(&match path {
            Some(path) => display_path(&path),
            None => t!("alert-sounds-built-in"),
        });
        self.switch.set(sound.enabled);
        self.widget.set_sensitive(sounds.enabled);
    }
}

fn kind_label(kind: SoundKind) -> String {
    match kind {
        SoundKind::VolumeChange => t!("alert-sounds-volume-change"),
        SoundKind::BatteryLow => t!("alert-sounds-battery-low"),
        SoundKind::PowerPlugged => t!("alert-sounds-power-plugged"),
        SoundKind::PowerUnplugged => t!("alert-sounds-power-unplugged"),
        SoundKind::Screenshot => t!("alert-sounds-screenshot"),
        SoundKind::Timer => t!("alert-sounds-timer"),
    }
}

fn choose_file(
    kind: SoundKind,
    root: &gtk::ScrolledWindow,
    sender: &ComponentSender<AlertSoundSettingsModel>,
) {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&t!("alert-sounds-file-filter")));
    for suffix in ["ogg", "oga", "mp3", "flac", "wav"] {
        filter.add_suffix(suffix);
    }
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);

    let dialog = gtk::FileDialog::builder()
        .title(t!("alert-sounds-file-dialog-title"))
        .modal(true)
        .filters(&filters)
        .build();

    let window = root.root().and_downcast::<gtk::Window>();
    let sender = sender.clone();
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |result| {
        if let Ok(file) = result
            && let Some(path) = file.path()
        {
            // The settings window may have closed in the meantime.
            let _ = sender
                .input_sender()
                .send(AlertSoundSettingsInput::FileChosen(kind, path));
        }
    });
}
