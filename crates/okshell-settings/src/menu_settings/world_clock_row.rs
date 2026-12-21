//! One row in the list of world clocks.

use crate::reorder_list::{RowId, drag_handle};
use okshell_config::schema::menus::WorldClockConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{ComponentParts, ComponentSender, SimpleComponent, gtk};

#[derive(Debug)]
pub struct WorldClockRowModel {
    clock: WorldClockConfig,
}

pub struct WorldClockRowInit {
    pub id: RowId,
    pub clock: WorldClockConfig,
}

#[derive(Debug)]
pub enum WorldClockRowOutput {
    Renamed(RowId, String),
    Remove(RowId),
}

#[relm4::component(pub)]
impl SimpleComponent for WorldClockRowModel {
    type Init = WorldClockRowInit;
    type Input = ();
    type Output = WorldClockRowOutput;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-row",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 8,

            #[local_ref]
            handle -> gtk::Image {},

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_hexpand: true,
                set_valign: gtk::Align::Center,
                set_spacing: 4,

                gtk::Entry {
                    add_css_class: "ok-entry-with-border",
                    set_placeholder_text: Some(&model.clock.city()),
                    set_tooltip_text: Some(&t!("world-clock-name")),
                    set_text: &model.clock.name,
                    connect_changed[sender] => move |entry| {
                        let name = entry.text().to_string();
                        let _ = sender.output(WorldClockRowOutput::Renamed(id, name));
                    },
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-row-subtitle"],
                    set_label: &model.clock.timezone,
                    set_halign: gtk::Align::Start,
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some(&t!("common-remove")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender] => move |_| {
                    let _ = sender.output(WorldClockRowOutput::Remove(id));
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let id = init.id;
        let model = WorldClockRowModel { clock: init.clock };
        let handle = &drag_handle();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }
}
