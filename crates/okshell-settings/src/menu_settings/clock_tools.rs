use crate::menu_settings::world_clock_list::{WorldClockListModel, WorldClockListOutput};
use okshell_config::schema::menus::{ClockToolsConfig, WorldClockConfig};
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug)]
pub struct ClockToolsConfigModel {
    config: ClockToolsConfig,
    world_clocks: Controller<WorldClockListModel>,
}

#[derive(Debug)]
pub enum ClockToolsConfigInput {
    WorldClocksChanged(Vec<WorldClockConfig>),
    FocusChanged(u32),
    ShortBreakChanged(u32),
    LongBreakChanged(u32),
    RoundsChanged(u32),
}

#[derive(Debug)]
pub enum ClockToolsConfigOutput {
    Changed(ClockToolsConfig),
}

#[relm4::component(pub)]
impl Component for ClockToolsConfigModel {
    type CommandOutput = ();
    type Input = ClockToolsConfigInput;
    type Output = ClockToolsConfigOutput;
    type Init = ClockToolsConfig;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            model.world_clocks.widget().clone() {
                set_margin_bottom: 16,
            },

            gtk::Label {
                set_css_classes: &["label-large-bold", "settings-section-title"],
                set_label: &t!("pomodoro-section"),
                set_halign: gtk::Align::Start,
            },

            #[name = "group"]
            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,
            },
        }
    }

    fn init(
        config: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let world_clocks = WorldClockListModel::builder()
            .launch(config.world_clocks.clone())
            .forward(sender.input_sender(), |output| match output {
                WorldClockListOutput::Changed(clocks) => {
                    ClockToolsConfigInput::WorldClocksChanged(clocks)
                }
            });

        let model = ClockToolsConfigModel {
            config,
            world_clocks,
        };

        let widgets = view_output!();

        let config = &model.config;
        let minutes = t!("pomodoro-in-minutes");
        type Message = fn(u32) -> ClockToolsConfigInput;
        let rows: [(String, String, f64, u32, Message); 4] = [
            (
                t!("pomodoro-focus"),
                minutes.clone(),
                180.0,
                config.focus_minutes,
                ClockToolsConfigInput::FocusChanged,
            ),
            (
                t!("pomodoro-short-break"),
                minutes.clone(),
                60.0,
                config.short_break_minutes,
                ClockToolsConfigInput::ShortBreakChanged,
            ),
            (
                t!("pomodoro-long-break"),
                minutes,
                120.0,
                config.long_break_minutes,
                ClockToolsConfigInput::LongBreakChanged,
            ),
            (
                t!("pomodoro-rounds"),
                t!("pomodoro-rounds-description"),
                12.0,
                config.rounds,
                ClockToolsConfigInput::RoundsChanged,
            ),
        ];
        for (title, description, max, value, message) in rows {
            let spin = gtk::SpinButton::with_range(1.0, max, 1.0);
            spin.set_valign(gtk::Align::Center);
            spin.set_value(value.into());
            let sender = sender.clone();
            spin.connect_value_changed(move |s| sender.input(message(s.value() as u32)));
            widgets
                .group
                .append(&build_row(&title, &description, &spin));
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ClockToolsConfigInput::WorldClocksChanged(clocks) => self.config.world_clocks = clocks,
            ClockToolsConfigInput::FocusChanged(v) => self.config.focus_minutes = v,
            ClockToolsConfigInput::ShortBreakChanged(v) => self.config.short_break_minutes = v,
            ClockToolsConfigInput::LongBreakChanged(v) => self.config.long_break_minutes = v,
            ClockToolsConfigInput::RoundsChanged(v) => self.config.rounds = v,
        }
        let _ = sender.output(ClockToolsConfigOutput::Changed(self.config.clone()));
    }
}

fn build_row(title: &str, description: &str, control: &gtk::SpinButton) -> gtk::Box {
    let title = gtk::Label::builder()
        .label(title)
        .halign(gtk::Align::Start)
        .css_classes(["label-medium", "settings-row-title"])
        .build();
    let description = gtk::Label::builder()
        .label(description)
        .halign(gtk::Align::Start)
        .xalign(0.0)
        .wrap(true)
        .natural_wrap_mode(gtk::NaturalWrapMode::None)
        .css_classes(["label-small", "settings-row-subtitle"])
        .build();
    let texts = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .valign(gtk::Align::Center)
        .build();
    texts.append(&title);
    texts.append(&description);

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&texts);
    row.append(control);
    row
}
