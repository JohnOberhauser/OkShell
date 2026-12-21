use super::ticker::Ticker;
use okshell_common::scoped_effects::EffectScope;
use okshell_i18n::t;
use okshell_timers::{
    Stopwatch, now_ms, pause_stopwatch, record_lap, reset_stopwatch, start_stopwatch, timers_state,
};
use okshell_utils::clear_box::clear_box;
use reactive_graph::traits::With;
use relm4::gtk::{self, prelude::*};
use relm4::{Component, ComponentParts, ComponentSender};
use std::time::Duration;

#[derive(Debug)]
pub(crate) struct StopwatchPageModel {
    stopwatch: Stopwatch,
    elapsed_ms: i64,
    mapped: bool,
    ticker: Ticker,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum StopwatchPageInput {
    Tick,
    MappedChanged(bool),
    StartPauseClicked,
    LapResetClicked,
    StopwatchEffect(Stopwatch),
}

#[derive(Debug)]
pub(crate) enum StopwatchPageOutput {}

pub(crate) struct StopwatchPageInit {}

#[relm4::component(pub)]
impl Component for StopwatchPageModel {
    type CommandOutput = ();
    type Input = StopwatchPageInput;
    type Output = StopwatchPageOutput;
    type Init = StopwatchPageInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,
            set_hexpand: true,
            set_valign: gtk::Align::Center,
            connect_map[sender] => move |_| {
                sender.input(StopwatchPageInput::MappedChanged(true));
            },
            connect_unmap[sender] => move |_| {
                sender.input(StopwatchPageInput::MappedChanged(false));
            },

            gtk::Label {
                add_css_class: "label-xxxl-bold",
                add_css_class: "clock-tools-time",
                #[watch]
                set_label: &format_elapsed(model.elapsed_ms),
            },

            gtk::Box {
                set_halign: gtk::Align::Center,
                set_spacing: 8,

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    #[watch]
                    set_sensitive: model.stopwatch.is_running() || model.elapsed_ms > 0,
                    connect_clicked[sender] => move |_| {
                        sender.input(StopwatchPageInput::LapResetClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        #[watch]
                        set_label: &if model.stopwatch.is_running() {
                            t!("clock-tools-lap")
                        } else {
                            t!("common-reset")
                        },
                    },
                },

                gtk::Button {
                    add_css_class: "ok-button-primary",
                    connect_clicked[sender] => move |_| {
                        sender.input(StopwatchPageInput::StartPauseClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-medium-bold-primary",
                        #[watch]
                        set_label: &if model.stopwatch.is_running() {
                            t!("clock-tools-pause")
                        } else if model.elapsed_ms > 0 {
                            t!("clock-tools-resume")
                        } else {
                            t!("clock-tools-start")
                        },
                    },
                },
            },

            gtk::ScrolledWindow {
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_propagate_natural_height: true,
                set_max_content_height: 160,
                #[watch]
                set_visible: !model.stopwatch.laps_ms.is_empty(),

                #[name = "laps"]
                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 4,
                },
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
        // Also runs right away, which fills in the saved state.
        effects.push(move |_| {
            let stopwatch = timers_state().with(|s| s.stopwatch.clone());
            sender_clone.input(StopwatchPageInput::StopwatchEffect(stopwatch));
        });

        let model = StopwatchPageModel {
            stopwatch: Stopwatch::default(),
            elapsed_ms: 0,
            mapped: false,
            ticker: Ticker::default(),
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
        match message {
            StopwatchPageInput::Tick => {}
            StopwatchPageInput::MappedChanged(mapped) => self.mapped = mapped,
            StopwatchPageInput::StartPauseClicked => {
                if self.stopwatch.is_running() {
                    pause_stopwatch();
                } else {
                    start_stopwatch();
                }
            }
            StopwatchPageInput::LapResetClicked => {
                if self.stopwatch.is_running() {
                    record_lap();
                } else {
                    reset_stopwatch();
                }
            }
            StopwatchPageInput::StopwatchEffect(stopwatch) => {
                if stopwatch.laps_ms != self.stopwatch.laps_ms {
                    show_laps(&widgets.laps, &stopwatch.laps_ms);
                }
                self.stopwatch = stopwatch;
            }
        }

        self.elapsed_ms = self.stopwatch.elapsed_ms(now_ms());

        let tick_sender = sender.clone();
        self.ticker.set_active(
            self.mapped && self.stopwatch.is_running(),
            Duration::from_millis(100),
            move || tick_sender.input(StopwatchPageInput::Tick),
        );

        self.update_view(widgets, sender);
    }
}

/// Lists the laps, newest first: number, lap time and total time.
fn show_laps(container: &gtk::Box, laps_ms: &[i64]) {
    clear_box(container);
    for (index, total) in laps_ms.iter().enumerate().rev() {
        let number = index + 1;
        let previous = if index == 0 { 0 } else { laps_ms[index - 1] };
        let row = gtk::Box::builder().homogeneous(true).build();
        for (text, class, xalign) in [
            (
                t!("clock-tools-lap-number", number = number),
                "label-small-variant",
                0.0,
            ),
            (format_elapsed(total - previous), "label-small-bold", 0.5),
            (format_elapsed(*total), "label-small-variant", 1.0),
        ] {
            let label = gtk::Label::builder().label(text).xalign(xalign).build();
            label.add_css_class(class);
            label.add_css_class("clock-tools-time");
            row.append(&label);
        }
        container.append(&row);
    }
}

fn format_elapsed(ms: i64) -> String {
    let tenths = ms / 100;
    let seconds = tenths / 10;
    let (h, m, s, t) = (seconds / 3600, seconds / 60 % 60, seconds % 60, tenths % 10);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{t}")
    } else {
        format!("{m:02}:{s:02}.{t}")
    }
}

#[cfg(test)]
mod tests {
    use super::format_elapsed;

    #[test]
    fn elapsed_shows_tenths() {
        assert_eq!(format_elapsed(0), "00:00.0");
        assert_eq!(format_elapsed(61_250), "01:01.2");
        assert_eq!(format_elapsed(3_600_000), "1:00:00.0");
    }
}
