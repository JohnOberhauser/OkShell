//! One row in the list of world clocks.

use okshell_config::schema::menus::WorldClockConfig;
use okshell_i18n::t;
use relm4::factory::{DynamicIndex, FactoryComponent};
use relm4::gtk::prelude::*;
use relm4::{FactorySender, gtk};

#[derive(Debug)]
pub struct WorldClockRowModel {
    pub clock: WorldClockConfig,
}

#[derive(Debug)]
pub enum WorldClockRowInput {
    NameChanged(String),
}

#[derive(Debug)]
pub enum WorldClockRowOutput {
    Renamed,
    MoveUp(DynamicIndex),
    MoveDown(DynamicIndex),
    Remove(DynamicIndex),
}

#[relm4::factory(pub)]
impl FactoryComponent for WorldClockRowModel {
    type Init = WorldClockConfig;
    type Input = WorldClockRowInput;
    type Output = WorldClockRowOutput;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-row",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 8,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                set_spacing: 4,

                gtk::Entry {
                    add_css_class: "ok-entry-with-border",
                    set_placeholder_text: Some(&self.clock.city()),
                    set_tooltip_text: Some(&t!("world-clock-name")),
                    set_text: &self.clock.name,
                    connect_changed[sender] => move |entry| {
                        sender.input(WorldClockRowInput::NameChanged(entry.text().to_string()));
                    },
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-row-subtitle"],
                    set_label: &self.clock.timezone,
                    set_halign: gtk::Align::Start,
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-up-symbolic",
                set_tooltip_text: Some(&t!("common-move-up")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    let _ = sender.output(WorldClockRowOutput::MoveUp(index.clone()));
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-down-symbolic",
                set_tooltip_text: Some(&t!("common-move-down")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    let _ = sender.output(WorldClockRowOutput::MoveDown(index.clone()));
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some(&t!("common-remove")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    let _ = sender.output(WorldClockRowOutput::Remove(index.clone()));
                },
            },
        }
    }

    fn init_model(clock: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        Self { clock }
    }

    fn update(&mut self, message: Self::Input, sender: FactorySender<Self>) {
        match message {
            WorldClockRowInput::NameChanged(name) => {
                self.clock.name = name;
                let _ = sender.output(WorldClockRowOutput::Renamed);
            }
        }
    }
}
