use super::time_spin::{TimeSpin, read_spin};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use okshell_i18n::t;
use okshell_timers::{
    Alarm, AlarmTime, Alarms, SNOOZE_MINUTES, add_alarm, delete_alarm, dismiss_alarm,
    format_alarm_time, set_alarm_enabled, set_alarm_time, snooze_alarm, timers_state,
};
use okshell_utils::clear_box::clear_box;
use reactive_graph::traits::{Get, GetUntracked, With, WithUntracked};
use relm4::gtk::{self, glib, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt};

#[derive(Debug)]
pub(crate) struct AlarmPageModel {
    alarms: Alarms,
    format_24_h: bool,
    editor: Option<Editor>,
    rows: Vec<Row>,
    day_buttons: Vec<gtk::Button>,
    _effects: EffectScope,
}

#[derive(Debug)]
struct Editor {
    /// `None` for a new alarm.
    id: Option<u64>,
    days: u8,
    /// Only used with the 12 hour format.
    pm: bool,
}

#[derive(Debug)]
struct Row {
    alarm: Alarm,
    switch: gtk::Switch,
    details: gtk::Label,
}

#[derive(Debug)]
pub(crate) enum AlarmPageInput {
    AddClicked,
    EditClicked(u64),
    DeleteClicked(u64),
    Switched(u64, bool),

    DayClicked(u8),
    PeriodClicked,
    CancelClicked,
    SaveClicked,

    SnoozeClicked,
    DismissClicked,

    AlarmsEffect(Alarms),
    FormatEffect(bool),
}

#[derive(Debug)]
pub(crate) enum AlarmPageOutput {}

pub(crate) struct AlarmPageInit {}

#[relm4::component(pub)]
impl Component for AlarmPageModel {
    type CommandOutput = ();
    type Input = AlarmPageInput;
    type Output = AlarmPageOutput;
    type Init = AlarmPageInit;

    view! {
        #[root]
        gtk::Stack {
            set_transition_type: gtk::StackTransitionType::Crossfade,
            set_transition_duration: 200,
            set_hexpand: true,
            set_vhomogeneous: false,
            set_interpolate_size: true,

            add_named[Some("list")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                gtk::Label {
                    add_css_class: "label-medium-variant",
                    set_label: &t!("alarm-none"),
                    #[watch]
                    set_visible: model.alarms.list.is_empty(),
                },

                gtk::ScrolledWindow {
                    set_hscrollbar_policy: gtk::PolicyType::Never,
                    set_propagate_natural_height: true,
                    set_max_content_height: 260,
                    #[watch]
                    set_visible: !model.alarms.list.is_empty(),

                    #[name = "rows"]
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 4,
                    },
                },

                gtk::Button {
                    add_css_class: "ok-button-primary",
                    set_halign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(AlarmPageInput::AddClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold-primary",
                        set_label: &t!("alarm-add"),
                    },
                },
            },

            add_named[Some("editor")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 12,

                    #[name = "hour"]
                    #[template]
                    TimeSpin {
                        set_tooltip_text: Some(&t!("clock-tools-hours")),
                    },

                    #[name = "minute"]
                    #[template]
                    TimeSpin {
                        set_range: (0.0, 59.0),
                        set_tooltip_text: Some(&t!("clock-tools-minutes")),
                    },

                    gtk::Button {
                        set_css_classes: &["ok-button-surface", "ok-button-surface-bordered"],
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_visible: !model.format_24_h,
                        connect_clicked[sender] => move |_| {
                            sender.input(AlarmPageInput::PeriodClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            #[watch]
                            set_label: if model.editor.as_ref().is_some_and(|e| e.pm) {
                                "pm"
                            } else {
                                "am"
                            },
                        },
                    },
                },

                #[name = "days"]
                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 4,
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 8,

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        connect_clicked[sender] => move |_| {
                            sender.input(AlarmPageInput::CancelClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("common-cancel"),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-primary",
                        connect_clicked[sender] => move |_| {
                            sender.input(AlarmPageInput::SaveClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold-primary",
                            set_label: &t!("alarm-save"),
                        },
                    },
                },
            },

            add_named[Some("ringing")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                gtk::Label {
                    add_css_class: "label-xxxl-bold",
                    add_css_class: "clock-tools-time",
                    #[watch]
                    set_label: &model
                        .alarms
                        .ringing_time()
                        .map(|time| format_alarm_time(time, model.format_24_h))
                        .unwrap_or_default(),
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 8,

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        connect_clicked[sender] => move |_| {
                            sender.input(AlarmPageInput::SnoozeClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("alarm-snooze", minutes = SNOOZE_MINUTES),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-primary",
                        connect_clicked[sender] => move |_| {
                            sender.input(AlarmPageInput::DismissClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold-primary",
                            set_label: &t!("alarm-dismiss"),
                        },
                    },
                },
            },

            #[watch]
            set_visible_child_name: if model.alarms.ringing.is_some() {
                "ringing"
            } else if model.editor.is_some() {
                "editor"
            } else {
                "list"
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        // Also runs right away, which fills in the saved alarms.
        effects.push(move |_| {
            let alarms = timers_state().with(|s| s.alarms.clone());
            sender_clone.input(AlarmPageInput::AlarmsEffect(alarms));
        });
        let general = config_manager().config().general();
        let format_24_h = general.clone().clock_format_24_h().get_untracked();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let format_24_h = general.clone().clock_format_24_h().get();
            sender_clone.input(AlarmPageInput::FormatEffect(format_24_h));
        });

        let day_buttons = (0..7).map(|day| build_day_button(day, &sender)).collect();

        let model = AlarmPageModel {
            alarms: Alarms::default(),
            format_24_h,
            editor: None,
            rows: Vec::new(),
            day_buttons,
            _effects: effects,
        };

        let widgets = view_output!();

        for button in &model.day_buttons {
            widgets.days.append(button);
        }
        set_hour_range(&widgets.hour, format_24_h);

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
            AlarmPageInput::AddClicked => {
                let hour = glib::DateTime::now_local().map_or(7, |now| (now.hour() + 1) % 24);
                self.open_editor(
                    widgets,
                    None,
                    AlarmTime {
                        hour: hour as u8,
                        minute: 0,
                        days: 0,
                    },
                );
            }
            AlarmPageInput::EditClicked(id) => {
                if let Some(time) = self.alarms.get(id).map(|a| a.time) {
                    self.open_editor(widgets, Some(id), time);
                }
            }
            AlarmPageInput::DeleteClicked(id) => delete_alarm(id),
            AlarmPageInput::Switched(id, on) => {
                // The switch is also set from here when the alarm changes.
                let is_on = timers_state().with_untracked(|s| s.alarms.get(id).map(Alarm::is_on));
                if is_on.is_some_and(|is_on| is_on != on) {
                    set_alarm_enabled(id, on);
                }
            }
            AlarmPageInput::DayClicked(day) => {
                if let Some(editor) = &mut self.editor {
                    editor.days ^= 1 << day;
                }
            }
            AlarmPageInput::PeriodClicked => {
                if let Some(editor) = &mut self.editor {
                    editor.pm = !editor.pm;
                }
            }
            AlarmPageInput::CancelClicked => self.editor = None,
            AlarmPageInput::SaveClicked => {
                if let Some(editor) = self.editor.take() {
                    let time = self.read_editor(widgets, &editor);
                    match editor.id {
                        Some(id) => set_alarm_time(id, time),
                        None => add_alarm(time),
                    }
                }
            }
            AlarmPageInput::SnoozeClicked => snooze_alarm(),
            AlarmPageInput::DismissClicked => dismiss_alarm(),
            AlarmPageInput::AlarmsEffect(alarms) => {
                self.alarms = alarms;
                self.show_rows(widgets, &sender);
            }
            AlarmPageInput::FormatEffect(format_24_h) => {
                if format_24_h != self.format_24_h {
                    let editor = self.editor.take();
                    let time = editor.as_ref().map(|e| self.read_editor(widgets, e));
                    self.format_24_h = format_24_h;
                    set_hour_range(&widgets.hour, format_24_h);
                    if let (Some(editor), Some(time)) = (editor, time) {
                        self.open_editor(widgets, editor.id, time);
                    }
                    self.rows.clear();
                    self.show_rows(widgets, &sender);
                }
            }
        }

        let days = self.editor.as_ref().map_or(0, |e| e.days);
        for (day, button) in self.day_buttons.iter().enumerate() {
            button.set_class_active("selected", days & (1 << day) != 0);
        }

        self.update_view(widgets, sender);
    }
}

impl AlarmPageModel {
    fn open_editor(&mut self, widgets: &AlarmPageModelWidgets, id: Option<u64>, time: AlarmTime) {
        let hour = if self.format_24_h {
            time.hour
        } else {
            (time.hour + 11) % 12 + 1
        };
        widgets.hour.set_value(hour.into());
        widgets.minute.set_value(time.minute.into());
        self.editor = Some(Editor {
            id,
            days: time.days,
            pm: time.hour >= 12,
        });
    }

    fn read_editor(&self, widgets: &AlarmPageModelWidgets, editor: &Editor) -> AlarmTime {
        let hour = read_spin(&widgets.hour) as u8;
        AlarmTime {
            hour: if self.format_24_h {
                hour
            } else {
                hour % 12 + if editor.pm { 12 } else { 0 }
            },
            minute: read_spin(&widgets.minute) as u8,
            days: editor.days,
        }
    }

    /// Updates the list. Rows are kept if they still show the same alarms, so
    /// that a switch can finish its animation.
    fn show_rows(&mut self, widgets: &AlarmPageModelWidgets, sender: &ComponentSender<Self>) {
        let list = &self.alarms.list;
        let same_alarms = self.rows.len() == list.len()
            && self
                .rows
                .iter()
                .zip(list)
                .all(|(row, alarm)| row.alarm.id == alarm.id && row.alarm.time == alarm.time);
        if !same_alarms {
            clear_box(&widgets.rows);
            self.rows = list
                .iter()
                .map(|alarm| build_row(alarm, self.format_24_h, &widgets.rows, sender))
                .collect();
        }
        for (row, alarm) in self.rows.iter_mut().zip(list) {
            row.switch.set_active(alarm.is_on());
            row.details.set_label(&details(alarm, self.format_24_h));
            row.alarm = alarm.clone();
        }
    }
}

fn build_row(
    alarm: &Alarm,
    format_24_h: bool,
    container: &gtk::Box,
    sender: &ComponentSender<AlarmPageModel>,
) -> Row {
    let id = alarm.id;

    let time = gtk::Label::builder()
        .label(format_alarm_time(alarm.time, format_24_h))
        .xalign(0.0)
        .build();
    time.set_css_classes(&["label-xl-bold", "clock-tools-time"]);
    let details = gtk::Label::builder().xalign(0.0).wrap(true).build();
    details.add_css_class("label-small-variant");
    let texts = gtk::Box::new(gtk::Orientation::Vertical, 0);
    texts.append(&time);
    texts.append(&details);

    let edit = gtk::Button::builder().child(&texts).hexpand(true).build();
    edit.add_css_class("ok-button-surface");
    let s = sender.clone();
    edit.connect_clicked(move |_| s.input(AlarmPageInput::EditClicked(id)));

    let switch = gtk::Switch::builder()
        .valign(gtk::Align::Center)
        .active(alarm.is_on())
        .build();
    let s = sender.clone();
    switch.connect_active_notify(move |switch| {
        s.input(AlarmPageInput::Switched(id, switch.is_active()));
    });

    let delete = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name("trash-symbolic"))
        .tooltip_text(t!("common-delete"))
        .valign(gtk::Align::Center)
        .build();
    delete.add_css_class("ok-button-surface");
    let s = sender.clone();
    delete.connect_clicked(move |_| s.input(AlarmPageInput::DeleteClicked(id)));

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.append(&edit);
    row.append(&switch);
    row.append(&delete);
    container.append(&row);

    Row {
        alarm: alarm.clone(),
        switch,
        details,
    }
}

fn build_day_button(day: u8, sender: &ComponentSender<AlarmPageModel>) -> gtk::Button {
    let label = gtk::Label::new(Some(&day_name(day)));
    label.add_css_class("label-small-bold");
    let button = gtk::Button::builder().child(&label).build();
    button.set_css_classes(&[
        "ok-button-surface",
        "ok-button-surface-bordered",
        "clock-tools-day",
    ]);
    let sender = sender.clone();
    button.connect_clicked(move |_| sender.input(AlarmPageInput::DayClicked(day)));
    button
}

fn set_hour_range(hour: &gtk::SpinButton, format_24_h: bool) {
    if format_24_h {
        hour.set_range(0.0, 23.0);
    } else {
        hour.set_range(1.0, 12.0);
    }
}

/// The second line of a row: when the alarm repeats, or its snooze.
fn details(alarm: &Alarm, format_24_h: bool) -> String {
    if let Some(until) = alarm
        .snoozed_until_ms
        .and_then(|ms| glib::DateTime::from_unix_local(ms / 1000).ok())
    {
        let time = AlarmTime {
            hour: until.hour() as u8,
            minute: until.minute() as u8,
            days: 0,
        };
        return t!(
            "alarm-snoozed-until",
            time = format_alarm_time(time, format_24_h)
        );
    }
    match alarm.time.days {
        0 => t!("alarm-once"),
        AlarmTime::EVERY_DAY => t!("alarm-every-day"),
        AlarmTime::WEEKDAYS => t!("alarm-weekdays"),
        days => (0..7)
            .filter(|day| days & (1 << day) != 0)
            .map(day_name)
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// The short name of a day in the user's language. 0 is Monday.
fn day_name(day: u8) -> String {
    // 2024-01-01 was a Monday.
    glib::DateTime::from_utc(2024, 1, 1 + i32::from(day), 0, 0, 0.0)
        .and_then(|date| date.format("%a"))
        .map(|name| name.to_string())
        .unwrap_or_default()
}
