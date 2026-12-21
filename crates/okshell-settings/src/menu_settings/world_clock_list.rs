//! The editable list of world clocks, with a searchable timezone picker.

use crate::menu_settings::timezones::{load_timezones, matches_search};
use crate::menu_settings::world_clock_row::{
    WorldClockRowInit, WorldClockRowModel, WorldClockRowOutput,
};
use crate::reorder_list::{DraggableRow, ReorderList, RowId};
use okshell_config::schema::menus::WorldClockConfig;
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct WorldClockListModel {
    clocks: ReorderList<WorldClockConfig>,
    timezones: Vec<String>,
}

#[derive(Debug)]
pub enum WorldClockListInput {
    /// Index into the timezones on offer.
    TimezonePicked(usize),
    Renamed(RowId, String),
    /// Dragged into a new order.
    Reordered(Vec<RowId>),
    Remove(RowId),
}

#[derive(Debug)]
pub enum WorldClockListOutput {
    Changed(Vec<WorldClockConfig>),
}

#[relm4::component(pub)]
impl Component for WorldClockListModel {
    type CommandOutput = ();
    type Input = WorldClockListInput;
    type Output = WorldClockListOutput;
    type Init = Vec<WorldClockConfig>;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                set_css_classes: &["label-large-bold", "settings-section-title"],
                set_label: &t!("world-clocks-section"),
                set_halign: gtk::Align::Start,
            },

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,

                #[local_ref]
                clock_list -> gtk::Overlay {
                    add_css_class: "settings-widget-list",
                },

                gtk::Box {
                    add_css_class: "settings-row",

                    #[name = "add_button"]
                    gtk::MenuButton {
                        add_css_class: "settings-add-button",
                        set_label: &t!("world-clock-add"),
                        set_halign: gtk::Align::Start,
                        set_always_show_arrow: false,
                        set_visible: !model.timezones.is_empty(),
                    },

                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        set_label: &t!("world-clock-no-timezones"),
                        set_visible: model.timezones.is_empty(),
                        set_xalign: 0.0,
                        set_wrap: true,
                    },
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let row_sender = sender.input_sender().clone();
        let clocks = ReorderList::new(
            init,
            move |id, clock: &WorldClockConfig| {
                let controller = WorldClockRowModel::builder()
                    .launch(WorldClockRowInit {
                        id,
                        clock: clock.clone(),
                    })
                    .forward(&row_sender, |output| match output {
                        WorldClockRowOutput::Renamed(id, name) => {
                            WorldClockListInput::Renamed(id, name)
                        }
                        WorldClockRowOutput::Remove(id) => WorldClockListInput::Remove(id),
                    });
                let handle = controller.widgets().handle.clone();
                Box::new(DraggableRow::new(controller, handle))
            },
            sender.input_sender(),
            WorldClockListInput::Reordered,
        );

        let model = WorldClockListModel {
            clocks,
            timezones: load_timezones(),
        };

        let clock_list = model.clocks.widget();
        let widgets = view_output!();

        widgets
            .add_button
            .set_popover(Some(&build_picker(&model.timezones, &sender)));

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            WorldClockListInput::TimezonePicked(index) => {
                let Some(timezone) = self.timezones.get(index) else {
                    return;
                };
                self.clocks.push(WorldClockConfig {
                    timezone: timezone.clone(),
                    name: String::new(),
                });
            }
            WorldClockListInput::Renamed(id, name) => {
                let Some(clock) = self.clocks.get(id) else {
                    return;
                };
                let timezone = clock.timezone.clone();
                self.clocks.set(id, WorldClockConfig { timezone, name });
            }
            WorldClockListInput::Reordered(order) => {
                if !self.clocks.apply_order(&order) {
                    return;
                }
            }
            WorldClockListInput::Remove(id) => self.clocks.remove(id),
        }
        let clocks = self.clocks.iter().cloned().collect();
        let _ = sender.output(WorldClockListOutput::Changed(clocks));
    }
}

fn build_picker(
    timezones: &[String],
    sender: &ComponentSender<WorldClockListModel>,
) -> gtk::Popover {
    let search = gtk::Entry::builder()
        .placeholder_text(t!("common-search"))
        .css_classes(["ok-entry-with-border"])
        .build();

    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .css_classes(["settings-timezone-list"])
        .build();
    for timezone in timezones {
        let label = gtk::Label::builder()
            .label(timezone.replace('_', " "))
            .xalign(0.0)
            .css_classes(["label-small"])
            .build();
        list.append(&label);
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(280)
        .min_content_height(300)
        .child(&list)
        .build();

    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content.append(&search);
    content.append(&scroller);
    let popover = gtk::Popover::builder().child(&content).build();

    // Rows are in the same order as the timezones.
    let zones = timezones.to_vec();
    // Weak, since the search field's handlers hold the list.
    let entry = search.downgrade();
    list.set_filter_func(move |row| {
        zones
            .get(row.index() as usize)
            .zip(entry.upgrade())
            .is_some_and(|(zone, entry)| matches_search(zone, &entry.text()))
    });

    let s = sender.clone();
    let p = popover.downgrade();
    list.connect_row_activated(move |_, row| {
        s.input(WorldClockListInput::TimezonePicked(row.index() as usize));
        if let Some(popover) = p.upgrade() {
            popover.popdown();
        }
    });

    let l = list.clone();
    let adjustment = scroller.vadjustment();
    search.connect_changed(move |_| {
        l.invalidate_filter();
        adjustment.set_value(0.0);
    });

    // Enter picks the first match.
    let zones = timezones.to_vec();
    let l = list.clone();
    search.connect_activate(move |entry| {
        let text = entry.text();
        let first = zones.iter().position(|zone| matches_search(zone, &text));
        if let Some(row) = first.and_then(|index| l.row_at_index(index as i32)) {
            l.emit_by_name::<()>("row-activated", &[&row]);
        }
    });

    popover.connect_closed(move |_| search.set_text(""));

    popover
}
