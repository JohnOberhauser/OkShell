use super::ticker::Ticker;
use super::time_spin::{TimeSpin, read_spin};
use okshell_common::scoped_effects::EffectScope;
use okshell_i18n::t;
use okshell_timers::{
    Timer, TimerStatus, now_ms, pause_timer, reset_timer, resume_timer, start_timer, timers_state,
};
use reactive_graph::traits::{GetUntracked, With};
use relm4::gtk::{self, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::time::Duration;

const PRESET_MINUTES: [i64; 5] = [1, 5, 10, 15, 30];

#[derive(Debug)]
pub(crate) struct TimerPageModel {
    timer: Timer,
    remaining_ms: i64,
    overdue_ms: i64,
    mapped: bool,
    ticker: Ticker,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum TimerPageInput {
    Tick,
    MappedChanged(bool),
    StartClicked,
    PresetClicked(i64),
    PauseResumeClicked,
    ResetClicked,
    RestartClicked,
    TimerEffect(Timer),
}

#[derive(Debug)]
pub(crate) enum TimerPageOutput {}

pub(crate) struct TimerPageInit {}

#[relm4::component(pub)]
impl Component for TimerPageModel {
    type CommandOutput = ();
    type Input = TimerPageInput;
    type Output = TimerPageOutput;
    type Init = TimerPageInit;

    view! {
        #[root]
        gtk::Stack {
            set_transition_type: gtk::StackTransitionType::Crossfade,
            set_transition_duration: 200,
            set_hexpand: true,
            connect_map[sender] => move |_| {
                sender.input(TimerPageInput::MappedChanged(true));
            },
            connect_unmap[sender] => move |_| {
                sender.input(TimerPageInput::MappedChanged(false));
            },

            add_named[Some("setup")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 12,

                    #[name = "hours"]
                    #[template]
                    TimeSpin {
                        set_range: (0.0, 99.0),
                        set_tooltip_text: Some(&t!("clock-tools-hours")),
                    },

                    #[name = "minutes"]
                    #[template]
                    TimeSpin {
                        set_range: (0.0, 59.0),
                        set_tooltip_text: Some(&t!("clock-tools-minutes")),
                    },

                    #[name = "seconds"]
                    #[template]
                    TimeSpin {
                        set_range: (0.0, 59.0),
                        set_tooltip_text: Some(&t!("clock-tools-seconds")),
                    },
                },

                #[name = "presets"]
                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 4,
                },

                gtk::Button {
                    add_css_class: "ok-button-primary",
                    set_halign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(TimerPageInput::StartClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold-primary",
                        set_label: &t!("clock-tools-start"),
                    },
                },
            },

            add_named[Some("active")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
                set_valign: gtk::Align::Center,

                gtk::Label {
                    add_css_class: "label-xxxl-bold",
                    add_css_class: "clock-tools-time",
                    #[watch]
                    set_label: &format_countdown(model.remaining_ms),
                },

                gtk::ProgressBar {
                    add_css_class: "ok-progress-bar",
                    #[watch]
                    set_fraction: model.remaining_ms as f64 / model.timer.duration_ms.max(1) as f64,
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 8,

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        connect_clicked[sender] => move |_| {
                            sender.input(TimerPageInput::ResetClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("common-reset"),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-primary",
                        connect_clicked[sender] => move |_| {
                            sender.input(TimerPageInput::PauseResumeClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold-primary",
                            #[watch]
                            set_label: &if matches!(model.timer.status, TimerStatus::Paused { .. }) {
                                t!("clock-tools-resume")
                            } else {
                                t!("clock-tools-pause")
                            },
                        },
                    },
                },
            },

            add_named[Some("finished")] = &gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
                set_valign: gtk::Align::Center,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("timer-times-up"),
                    },

                    gtk::Label {
                        add_css_class: "label-xxxl-bold",
                        add_css_class: "clock-tools-time",
                        #[watch]
                        set_label: &format_overdue(model.overdue_ms),
                    },
                },

                gtk::Box {
                    set_halign: gtk::Align::Center,
                    set_spacing: 8,

                    gtk::Button {
                        add_css_class: "ok-button-surface",
                        connect_clicked[sender] => move |_| {
                            sender.input(TimerPageInput::RestartClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("timer-restart"),
                        },
                    },

                    gtk::Button {
                        add_css_class: "ok-button-primary",
                        connect_clicked[sender] => move |_| {
                            sender.input(TimerPageInput::ResetClicked);
                        },

                        gtk::Label {
                            add_css_class: "label-medium-bold-primary",
                            set_label: &t!("alarm-dismiss"),
                        },
                    },
                },
            },

            #[watch]
            set_visible_child_name: match model.timer.status {
                TimerStatus::Idle => "setup",
                TimerStatus::Running { .. } | TimerStatus::Paused { .. } => "active",
                TimerStatus::Finished { .. } => "finished",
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
        effects.push(move |_| {
            let timer = timers_state().with(|s| s.timer.clone());
            sender_clone.input(TimerPageInput::TimerEffect(timer));
        });

        let timer = timers_state().get_untracked().timer;
        let model = TimerPageModel {
            remaining_ms: timer.remaining_ms(now_ms()),
            overdue_ms: timer.overdue_ms(now_ms()),
            timer,
            mapped: false,
            ticker: Ticker::default(),
            _effects: effects,
        };

        let widgets = view_output!();

        for minutes in PRESET_MINUTES {
            let label = gtk::Label::new(Some(&t!("clock-tools-preset-minutes", minutes = minutes)));
            label.add_css_class("label-small-bold");
            let button = gtk::Button::builder().child(&label).build();
            button.add_css_class("ok-button-surface");
            button.add_css_class("ok-button-surface-bordered");
            let sender = sender.clone();
            button.connect_clicked(move |_| {
                sender.input(TimerPageInput::PresetClicked(minutes));
            });
            widgets.presets.append(&button);
        }

        show_duration(&widgets, model.timer.duration_ms);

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
            TimerPageInput::Tick => {}
            TimerPageInput::MappedChanged(mapped) => self.mapped = mapped,
            TimerPageInput::StartClicked => {
                let duration_ms = read_duration(widgets);
                if duration_ms > 0 {
                    start_timer(duration_ms);
                }
            }
            TimerPageInput::PresetClicked(minutes) => start_timer(minutes * 60_000),
            TimerPageInput::PauseResumeClicked => match self.timer.status {
                TimerStatus::Paused { .. } => resume_timer(),
                _ => pause_timer(),
            },
            TimerPageInput::ResetClicked => reset_timer(),
            TimerPageInput::RestartClicked => start_timer(self.timer.duration_ms),
            TimerPageInput::TimerEffect(timer) => {
                // Only when it changes, to not overwrite a time being entered.
                if timer.duration_ms != self.timer.duration_ms {
                    show_duration(widgets, timer.duration_ms);
                }
                self.timer = timer;
            }
        }

        let now = now_ms();
        self.remaining_ms = self.timer.remaining_ms(now);
        self.overdue_ms = self.timer.overdue_ms(now);

        let counting = self.timer.is_running() || self.timer.is_finished();
        let tick_sender = sender.clone();
        self.ticker.set_active(
            self.mapped && counting,
            Duration::from_millis(200),
            move || tick_sender.input(TimerPageInput::Tick),
        );

        self.update_view(widgets, sender);
    }
}

fn show_duration(widgets: &TimerPageModelWidgets, duration_ms: i64) {
    let seconds = duration_ms / 1000;
    widgets.hours.set_value((seconds / 3600) as f64);
    widgets.minutes.set_value((seconds / 60 % 60) as f64);
    widgets.seconds.set_value((seconds % 60) as f64);
}

fn read_duration(widgets: &TimerPageModelWidgets) -> i64 {
    let value = |spin| i64::from(read_spin(spin));
    let seconds =
        value(&widgets.hours) * 3600 + value(&widgets.minutes) * 60 + value(&widgets.seconds);
    seconds * 1000
}

/// Rounds up, so a timer shows its full length first and 00:01 last.
pub(super) fn format_countdown(ms: i64) -> String {
    let seconds = (ms + 999) / 1000;
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Time since the timer ended, counting up from -00:00 in whole seconds.
fn format_overdue(ms: i64) -> String {
    format!("-{}", format_countdown(ms / 1000 * 1000))
}

#[cfg(test)]
mod tests {
    use super::{format_countdown, format_overdue};

    #[test]
    fn overdue_rounds_down() {
        assert_eq!(format_overdue(999), "-00:00");
        assert_eq!(format_overdue(42_500), "-00:42");
        assert_eq!(format_overdue(3_601_000), "-1:00:01");
    }

    #[test]
    fn countdown_rounds_up() {
        assert_eq!(format_countdown(300_000), "05:00");
        assert_eq!(format_countdown(299_001), "05:00");
        assert_eq!(format_countdown(299_000), "04:59");
        assert_eq!(format_countdown(1), "00:01");
        assert_eq!(format_countdown(0), "00:00");
        assert_eq!(format_countdown(3_600_000), "1:00:00");
    }
}
