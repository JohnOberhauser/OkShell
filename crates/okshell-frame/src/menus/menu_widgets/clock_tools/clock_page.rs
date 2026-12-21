use super::ticker::Ticker;
use crate::menus::menu_widgets::clock::{DATE_FORMAT, DAY_FORMAT, TIME_FORMAT_12, TIME_FORMAT_24};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use reactive_graph::traits::Get;
use relm4::gtk::{self, prelude::*};
use relm4::{ComponentParts, ComponentSender, SimpleComponent};
use std::time::Duration;
use time::OffsetDateTime;

#[derive(Debug)]
pub(crate) struct ClockPageModel {
    format_24_h: bool,
    time_label: String,
    day_label: String,
    date_label: String,
    ticker: Ticker,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum ClockPageInput {
    Tick,
    MappedChanged(bool),
    FormatEffect(bool),
}

#[derive(Debug)]
pub(crate) enum ClockPageOutput {}

pub(crate) struct ClockPageInit {}

#[relm4::component(pub)]
impl SimpleComponent for ClockPageModel {
    type Input = ClockPageInput;
    type Output = ClockPageOutput;
    type Init = ClockPageInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
            set_valign: gtk::Align::Center,
            connect_map[sender] => move |_| {
                sender.input(ClockPageInput::MappedChanged(true));
            },
            connect_unmap[sender] => move |_| {
                sender.input(ClockPageInput::MappedChanged(false));
            },

            gtk::Label {
                add_css_class: "label-xxxl-bold",
                add_css_class: "clock-tools-time",
                #[watch]
                set_label: model.time_label.as_str(),
            },

            gtk::Label {
                add_css_class: "label-medium-bold",
                #[watch]
                set_label: model.day_label.as_str(),
            },

            gtk::Label {
                add_css_class: "label-medium-variant",
                #[watch]
                set_label: model.date_label.as_str(),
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
            let format_24_h = config_manager()
                .config()
                .general()
                .clock_format_24_h()
                .get();
            sender_clone.input(ClockPageInput::FormatEffect(format_24_h));
        });

        let model = ClockPageModel {
            format_24_h: true,
            time_label: String::new(),
            day_label: String::new(),
            date_label: String::new(),
            ticker: Ticker::default(),
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>) {
        match message {
            ClockPageInput::Tick => {}
            ClockPageInput::MappedChanged(mapped) => {
                self.ticker
                    .set_active(mapped, Duration::from_secs(1), move || {
                        sender.input(ClockPageInput::Tick);
                    });
            }
            ClockPageInput::FormatEffect(format_24_h) => {
                self.format_24_h = format_24_h;
            }
        }

        let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
        let time_format = if self.format_24_h {
            &*TIME_FORMAT_24
        } else {
            &*TIME_FORMAT_12
        };
        self.time_label = now.format(time_format).unwrap();
        self.day_label = now.format(&*DAY_FORMAT).unwrap();
        self.date_label = now.format(&*DATE_FORMAT).unwrap();
    }
}
