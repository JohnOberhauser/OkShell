use super::ticker::Ticker;
use super::timer_page::format_countdown;
use okshell_common::scoped_effects::EffectScope;
use okshell_i18n::t;
use okshell_timers::{
    Pomodoro, PomodoroPhase, PomodoroSettings, TimerStatus, now_ms, pause_pomodoro, reset_pomodoro,
    resume_pomodoro, skip_pomodoro_phase, start_pomodoro, timers_state,
};
use reactive_graph::traits::{With, WithUntracked};
use relm4::gtk::{self, prelude::*};
use relm4::{ComponentParts, ComponentSender, SimpleComponent};
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct PomodoroPageModel {
    /// What this widget is configured to. Used for phases started from here.
    settings: PomodoroSettings,
    pomodoro: Pomodoro,
    duration_ms: i64,
    remaining_ms: i64,
    mapped: bool,
    ticker: Ticker,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum PomodoroPageInput {
    Tick,
    MappedChanged(bool),
    StartPauseClicked,
    SkipClicked,
    ResetClicked,
    PomodoroEffect(Pomodoro),
}

#[derive(Debug)]
pub(crate) enum PomodoroPageOutput {}

pub(crate) struct PomodoroPageInit {
    pub settings: PomodoroSettings,
}

#[relm4::component(pub)]
impl SimpleComponent for PomodoroPageModel {
    type Input = PomodoroPageInput;
    type Output = PomodoroPageOutput;
    type Init = PomodoroPageInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,
            set_hexpand: true,
            set_valign: gtk::Align::Center,
            connect_map[sender] => move |_| {
                sender.input(PomodoroPageInput::MappedChanged(true));
            },
            connect_unmap[sender] => move |_| {
                sender.input(PomodoroPageInput::MappedChanged(false));
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    #[watch]
                    set_label: &phase_name(model.pomodoro.phase),
                },

                gtk::Label {
                    add_css_class: "label-xxxl-bold",
                    add_css_class: "clock-tools-time",
                    #[watch]
                    set_label: &format_countdown(model.remaining_ms),
                },

                gtk::Label {
                    add_css_class: "label-small-variant",
                    #[watch]
                    set_label: &t!(
                        "pomodoro-round",
                        round = model.pomodoro.round,
                        rounds = model.settings.rounds.max(model.pomodoro.round)
                    ),
                },
            },

            gtk::ProgressBar {
                add_css_class: "ok-progress-bar",
                #[watch]
                set_fraction: model.remaining_ms as f64 / model.duration_ms.max(1) as f64,
            },

            gtk::Box {
                set_halign: gtk::Align::Center,
                set_spacing: 8,

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    #[watch]
                    set_sensitive: model.pomodoro.is_started(),
                    connect_clicked[sender] => move |_| {
                        sender.input(PomodoroPageInput::ResetClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("common-reset"),
                    },
                },

                gtk::Button {
                    add_css_class: "ok-button-primary",
                    connect_clicked[sender] => move |_| {
                        sender.input(PomodoroPageInput::StartPauseClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold-primary",
                        #[watch]
                        set_label: &match model.pomodoro.timer.status {
                            TimerStatus::Idle | TimerStatus::Finished { .. } => {
                                t!("clock-tools-start")
                            }
                            TimerStatus::Running { .. } => t!("clock-tools-pause"),
                            TimerStatus::Paused { .. } => t!("clock-tools-resume"),
                        },
                    },
                },

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    #[watch]
                    set_sensitive: model.pomodoro.is_started(),
                    connect_clicked[sender] => move |_| {
                        sender.input(PomodoroPageInput::SkipClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        set_label: &t!("pomodoro-skip"),
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let pomodoro = timers_state().with(|s| s.pomodoro.clone());
            sender_clone.input(PomodoroPageInput::PomodoroEffect(pomodoro));
        });

        let mut model = PomodoroPageModel {
            settings: params.settings,
            pomodoro: timers_state().with_untracked(|s| s.pomodoro.clone()),
            duration_ms: 0,
            remaining_ms: 0,
            mapped: false,
            ticker: Ticker::default(),
            _effects: effects,
        };
        model.refresh_time();

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            PomodoroPageInput::Tick => {}
            PomodoroPageInput::MappedChanged(mapped) => self.mapped = mapped,
            PomodoroPageInput::StartPauseClicked => match self.pomodoro.timer.status {
                TimerStatus::Idle | TimerStatus::Finished { .. } => start_pomodoro(self.settings),
                TimerStatus::Running { .. } => pause_pomodoro(),
                TimerStatus::Paused { .. } => resume_pomodoro(),
            },
            PomodoroPageInput::SkipClicked => skip_pomodoro_phase(self.settings),
            PomodoroPageInput::ResetClicked => reset_pomodoro(),
            PomodoroPageInput::PomodoroEffect(pomodoro) => self.pomodoro = pomodoro,
        }

        self.refresh_time();
        self.ticker.set_active(
            self.mapped && self.pomodoro.timer.is_running(),
            Duration::from_millis(200),
            move || sender.input(PomodoroPageInput::Tick),
        );
    }
}

impl PomodoroPageModel {
    fn refresh_time(&mut self) {
        let timer = &self.pomodoro.timer;
        if timer.status == TimerStatus::Idle {
            self.duration_ms = self.settings.duration_ms(self.pomodoro.phase);
            self.remaining_ms = self.duration_ms;
        } else {
            self.duration_ms = timer.duration_ms;
            self.remaining_ms = timer.remaining_ms(now_ms());
        }
    }
}

fn phase_name(phase: PomodoroPhase) -> String {
    match phase {
        PomodoroPhase::Focus => t!("pomodoro-focus"),
        PomodoroPhase::ShortBreak => t!("pomodoro-short-break"),
        PomodoroPhase::LongBreak => t!("pomodoro-long-break"),
    }
}
