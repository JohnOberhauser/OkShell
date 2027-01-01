use std::cell::{Cell as StdCell, RefCell};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use okshell_common::WatcherToken;
use okshell_config::schema::menus::ListHeight;
use okshell_i18n::t;
use okshell_services::sys_info_service;
use okshell_utils::sys_info::{format_memory, spawn_process_watcher};
use relm4::gtk::prelude::*;
use relm4::gtk::{cairo, gio, glib, pango};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use tracing::warn;
use wayle_sysinfo::types::ProcessData;

use super::process_details::{ProcessDetailsInput, ProcessDetailsModel, ProcessDetailsOutput};
use super::process_rows::{Lines, Row, flat_rows, tree_rows};
use crate::menus::list_height::{EXPANDED_MIN_HEIGHT, set_list_height};
use crate::menus::reveal::set_keyboard_input;

const LIST_PAGE: &str = "list";
const DETAILS_PAGE: &str = "details";
/// Some command lines are many thousands of characters long.
const MAX_COMMAND_LENGTH: usize = 1000;
const INDENT: i32 = 12;
/// Same as in the style sheet.
const EXPANDER_WIDTH: i32 = 16;
/// Above and below the text. Part of the cells' content, so that the lines of the tree
/// connect from one row to the next.
const CELL_PADDING: i32 = 4;
/// Deeper processes aren't indented further, so their names still fit.
const MAX_INDENTED_DEPTH: usize = 8;

pub(crate) struct ProcessesModel {
    sort: Sort,
    usage: SteadyUsage,
    /// What the list shows. Stays the same while paused.
    processes: Arc<[ProcessData]>,
    search: gtk::EntryBuffer,
    paused: bool,
    tree: bool,
    /// IDs of the processes whose branches are hidden in the tree.
    collapsed: HashSet<u32>,
    list: Rc<ProcessList>,
    details: Controller<ProcessDetailsModel>,
    page: &'static str,
    /// Whether the menu is open.
    revealed: bool,
    watcher_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum ProcessesInput {
    Shown,
    Hidden,
    ParentRevealChanged(bool),
    SearchChanged,
    ClearSearch,
    PauseClicked,
    TreeClicked,
    /// The arrow of the process with this ID was clicked.
    ExpanderClicked(u32),
    /// A column header was clicked.
    SortChanged,
    ProcessClicked(ProcessData),
    BackClicked,
}

#[derive(Debug)]
pub(crate) enum ProcessesOutput {}

pub(crate) struct ProcessesInit {
    pub(crate) height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum ProcessesCommandOutput {
    ProcessesChanged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Column {
    Name,
    Pid,
    User,
    Command,
    Cpu,
    Memory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sort {
    column: Column,
    descending: bool,
}

#[relm4::component(pub)]
impl Component for ProcessesModel {
    type CommandOutput = ProcessesCommandOutput;
    type Input = ProcessesInput;
    type Output = ProcessesOutput;
    type Init = ProcessesInit;

    view! {
        #[root]
        gtk::Box {
            set_css_classes: &["processes-menu-widget"],
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,
            set_hexpand: true,
            // Reading every process is a lot of work, so only do it while the list is visible.
            connect_map => ProcessesInput::Shown,
            connect_unmap => ProcessesInput::Hidden,

            gtk::CenterBox {
                set_hexpand: true,

                #[wrap(Some)]
                set_start_widget = &gtk::Image {
                    add_css_class: "image-surface",
                    set_hexpand: true,
                    set_halign: gtk::Align::End,
                    set_valign: gtk::Align::Center,
                    set_margin_end: 8,
                    set_icon_name: Some("processes-symbolic"),
                },

                #[wrap(Some)]
                set_center_widget = &gtk::Label {
                    add_css_class: "label-large-bold",
                    set_label: &t!("sysinfo-processes"),
                },
            },

            gtk::Stack {
                set_transition_type: gtk::StackTransitionType::Crossfade,
                set_transition_duration: 200,
                set_hexpand: true,
                // Follow the height of the current page.
                set_vhomogeneous: false,
                set_interpolate_size: true,

                add_named[Some(LIST_PAGE)] = &gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 8,

                        gtk::Entry {
                            add_css_class: "ok-entry-with-border",
                            set_hexpand: true,
                            set_placeholder_text: Some(&t!("common-search")),
                            set_buffer: &model.search,
                            connect_changed => ProcessesInput::SearchChanged,
                            #[watch]
                            set_icon_from_icon_name: (
                                gtk::EntryIconPosition::Secondary,
                                (model.search.length() > 0).then_some("close-symbolic"),
                            ),
                            connect_icon_press[sender] => move |_, _| {
                                sender.input(ProcessesInput::ClearSearch);
                            },
                        },

                        gtk::Button {
                            #[watch]
                            set_css_classes: button_classes(model.tree),
                            set_tooltip_text: Some(&t!("sysinfo-processes-tree")),
                            connect_clicked => ProcessesInput::TreeClicked,

                            gtk::Image {
                                set_icon_name: Some("tree-symbolic"),
                            },
                        },

                        gtk::Button {
                            #[watch]
                            set_css_classes: button_classes(model.paused),
                            #[watch]
                            set_tooltip_text: Some(&if model.paused {
                                t!("sysinfo-processes-resume")
                            } else {
                                t!("sysinfo-processes-pause")
                            }),
                            connect_clicked => ProcessesInput::PauseClicked,

                            gtk::Image {
                                #[watch]
                                set_icon_name: Some(if model.paused {
                                    "media-play-symbolic"
                                } else {
                                    "media-pause-symbolic"
                                }),
                            },
                        },
                    },

                    gtk::Overlay {
                        add_overlay = &gtk::Label {
                            add_css_class: "label-small-variant",
                            set_can_target: false,
                            set_label: &t!("sysinfo-processes-none-found"),
                            #[watch]
                            set_visible: model.search.length() > 0 && model.list.is_empty(),
                        },

                        #[wrap(Some)]
                        #[name = "list_window"]
                        set_child = &gtk::ScrolledWindow {
                            set_vscrollbar_policy: gtk::PolicyType::Automatic,
                            set_hscrollbar_policy: gtk::PolicyType::Never,
                            set_child: Some(&model.list.view),
                        },
                    },
                },

                add_named: (model.details.widget(), Some(DETAILS_PAGE)),

                #[watch]
                set_visible_child_name: model.page,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let sort = Sort {
            column: Column::Cpu,
            descending: true,
        };
        let sort_sender = sender.input_sender().clone();
        let click_sender = sender.clone();
        let expander_sender = sender.clone();
        let list = ProcessList::new(
            sort,
            move || {
                // GTK also changes the sorter while it destroys the list. By then the component
                // is gone, and `ComponentSender::input` would panic.
                let _ = sort_sender.send(ProcessesInput::SortChanged);
            },
            move |process| click_sender.input(ProcessesInput::ProcessClicked(process)),
            move |pid| expander_sender.input(ProcessesInput::ExpanderClicked(pid)),
        );
        let details =
            ProcessDetailsModel::builder()
                .launch(())
                .forward(sender.input_sender(), |output| match output {
                    ProcessDetailsOutput::Back => ProcessesInput::BackClicked,
                });
        let model = ProcessesModel {
            sort,
            usage: SteadyUsage::default(),
            processes: Arc::default(),
            search: gtk::EntryBuffer::default(),
            paused: false,
            tree: false,
            collapsed: HashSet::new(),
            list,
            details,
            page: LIST_PAGE,
            revealed: false,
            watcher_token: WatcherToken::new(),
        };
        let widgets = view_output!();
        set_list_height(&widgets.list_window, params.height, EXPANDED_MIN_HEIGHT);

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match message {
            ProcessesInput::ParentRevealChanged(revealed) => {
                self.revealed = revealed;
                self.update_keyboard_input(root);
            }
            ProcessesInput::Shown => {
                self.usage = SteadyUsage::default();
                self.list.scroll_to_top();
                spawn_process_watcher(&sender, self.watcher_token.reset(), || {
                    ProcessesCommandOutput::ProcessesChanged
                });
            }
            ProcessesInput::Hidden => {
                self.watcher_token = WatcherToken::new();
                self.show_list();
                self.update_keyboard_input(root);
                self.paused = false;
                self.search.set_text("");
            }
            ProcessesInput::SearchChanged => {
                self.update_rows();
                self.list.scroll_to_top();
            }
            ProcessesInput::ClearSearch => self.search.set_text(""),
            ProcessesInput::PauseClicked => {
                self.paused = !self.paused;
                if !self.paused {
                    self.refresh();
                }
            }
            ProcessesInput::ExpanderClicked(pid) => {
                if !self.collapsed.remove(&pid) {
                    self.collapsed.insert(pid);
                }
                self.update_rows();
            }
            ProcessesInput::TreeClicked => {
                self.tree = !self.tree;
                self.list.set_tree(self.tree);
                self.update_rows();
                self.list.scroll_to_top();
            }
            ProcessesInput::SortChanged => {
                let Some(clicked) = self.list.sort() else {
                    return;
                };
                // Headers start ascending, but for usage the highest is what matters.
                // Changing it sends this message again.
                if clicked.column != self.sort.column
                    && clicked.column.is_usage()
                    && !clicked.descending
                {
                    self.list.sort_by(Sort {
                        descending: true,
                        ..clicked
                    });
                    return;
                }
                if clicked != self.sort {
                    self.sort = clicked;
                    // Start with the exact order.
                    self.usage = SteadyUsage::default();
                    self.usage.update(&self.processes);
                    self.update_rows();
                    self.list.scroll_to_top();
                }
            }
            ProcessesInput::ProcessClicked(process) => {
                self.details.emit(ProcessDetailsInput::Open(process));
                // Fills in the parent's name.
                self.details.emit(ProcessDetailsInput::Update(
                    sys_info_service().processes.get(),
                ));
                self.page = DETAILS_PAGE;
                self.update_keyboard_input(root);
            }
            ProcessesInput::BackClicked => {
                self.show_list();
                self.update_keyboard_input(root);
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            ProcessesCommandOutput::ProcessesChanged => {
                if self.page == DETAILS_PAGE {
                    self.details.emit(ProcessDetailsInput::Update(
                        sys_info_service().processes.get(),
                    ));
                }
                if !self.paused {
                    self.refresh();
                }
            }
        }
    }
}

impl ProcessesModel {
    /// Shows the latest reading.
    fn refresh(&mut self) {
        self.processes = sys_info_service().processes.get();
        self.usage.update(&self.processes);
        // The ID of a process that ended can be reused.
        if !self.collapsed.is_empty() {
            let running: HashSet<u32> = self.processes.iter().map(|p| p.pid).collect();
            self.collapsed.retain(|pid| running.contains(pid));
        }
        self.update_rows();
    }

    fn update_rows(&self) {
        let processes = self.processes.to_vec();
        let search = self.search.text();
        let compare = |a: &ProcessData, b: &ProcessData| self.sort.compare(a, b, &self.usage);
        self.list.set_rows(if self.tree {
            tree_rows(
                processes,
                &search,
                self.sort.column.is_usage(),
                &self.collapsed,
                compare,
            )
        } else {
            flat_rows(processes, &search, compare)
        });
    }

    /// Only the list has something to type in. Taking the keyboard on the details page would
    /// just keep it from other programs.
    fn update_keyboard_input(&self, root: &gtk::Box) {
        set_keyboard_input(root, self.revealed && self.page == LIST_PAGE);
    }

    fn show_list(&mut self) {
        self.page = LIST_PAGE;
        self.details.emit(ProcessDetailsInput::Close);
    }
}

impl Column {
    const ALL: [Self; 6] = [
        Self::Name,
        Self::Pid,
        Self::User,
        Self::Command,
        Self::Cpu,
        Self::Memory,
    ];

    fn title(self) -> String {
        match self {
            Self::Name => t!("sysinfo-process-name"),
            Self::Pid => t!("sysinfo-process-pid"),
            Self::User => t!("sysinfo-process-user"),
            Self::Command => t!("sysinfo-process-command"),
            Self::Cpu => t!("sysinfo-cpu"),
            Self::Memory => t!("sysinfo-memory"),
        }
    }

    /// In characters. Fixed, so columns don't move when their content changes.
    /// The tree needs more room for names, which the command gives up.
    fn width(self, tree: bool) -> i32 {
        match self {
            Self::Name if tree => 20,
            Self::Command if tree => 8,
            Self::Name | Self::Command => 14,
            Self::Pid => 7,
            Self::User => 8,
            Self::Cpu => 6,
            Self::Memory => 7,
        }
    }

    fn is_usage(self) -> bool {
        matches!(self, Self::Cpu | Self::Memory)
    }

    /// Whether the column takes up leftover space.
    fn expands(self) -> bool {
        matches!(self, Self::Name | Self::Command)
    }

    fn text(self, row: &Row) -> String {
        let process = &row.process;
        match self {
            Self::Name => process.name.clone(),
            Self::Pid => process.pid.to_string(),
            Self::User => process.user.clone(),
            Self::Command => short_command(process).to_owned(),
            Self::Cpu => format!("{:.1}%", row.cpu_percent),
            Self::Memory => format_memory(row.memory_bytes),
        }
    }
}

impl Sort {
    fn compare(self, a: &ProcessData, b: &ProcessData, usage: &SteadyUsage) -> Ordering {
        let (usage_a, usage_b) = (usage.get(a), usage.get(b));
        let order = match self.column {
            Column::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Column::Pid => a.pid.cmp(&b.pid),
            Column::User => a.user.cmp(&b.user),
            Column::Command => a.command.cmp(&b.command),
            Column::Cpu => usage_a.cpu.total_cmp(&usage_b.cpu),
            Column::Memory => usage_a.memory.total_cmp(&usage_b.memory),
        };
        let order = if self.descending {
            order.reverse()
        } else {
            order
        };
        // Most processes are idle, so put the bigger ones first among equals.
        order
            .then_with(|| usage_b.memory.total_cmp(&usage_a.memory))
            .then_with(|| a.pid.cmp(&b.pid))
    }
}

/// The usage that processes are sorted by.
///
/// It only follows the real usage once that has clearly changed. Most processes use next
/// to nothing, and the tiny differences between them would shuffle the rows on every update.
#[derive(Default)]
struct SteadyUsage {
    processes: HashMap<u32, Usage>,
}

#[derive(Debug, Clone, Copy, Default)]
struct Usage {
    cpu: f32,
    /// Evens out short spikes.
    average_cpu: f32,
    memory: f32,
}

impl SteadyUsage {
    fn update(&mut self, processes: &[ProcessData]) {
        self.processes = processes
            .iter()
            .map(|process| {
                let memory = process.memory_bytes as f32;
                let usage = match self.processes.get(&process.pid) {
                    Some(old) => {
                        let average_cpu = old.average_cpu * 0.7 + process.cpu_percent * 0.3;
                        Usage {
                            cpu: follow(old.cpu, average_cpu, (old.cpu * 0.1).max(0.2)),
                            average_cpu,
                            memory: follow(old.memory, memory, old.memory * 0.02),
                        }
                    }
                    None => Usage {
                        cpu: process.cpu_percent,
                        average_cpu: process.cpu_percent,
                        memory,
                    },
                };
                (process.pid, usage)
            })
            .collect();
    }

    fn get(&self, process: &ProcessData) -> Usage {
        self.processes
            .get(&process.pid)
            .copied()
            .unwrap_or_default()
    }
}

/// `old`, or `new` if it's more than `tolerance` away.
fn follow(old: f32, new: f32, tolerance: f32) -> f32 {
    if (new - old).abs() > tolerance {
        new
    } else {
        old
    }
}

impl Branch {
    fn show(&self, row: &Row, tree: bool) {
        self.content
            .set_margin_start(row.depth.min(MAX_INDENTED_DEPTH) as i32 * INDENT);
        if *self.lines.borrow() != row.lines {
            self.lines.replace(row.lines.clone());
            self.line_area.queue_draw();
        }

        // Without children it still takes up space, so that names line up.
        self.expander.set_visible(tree);
        self.expander
            .set_opacity(if row.collapsed.is_some() { 1.0 } else { 0.0 });
        self.expander.set_sensitive(row.collapsed.is_some());
        self.expander.set_can_target(row.collapsed.is_some());

        let collapsed = row.collapsed == Some(true);
        if let Some(image) = self.expander.child().and_downcast::<gtk::Image>() {
            image.set_icon_name(Some(if collapsed {
                "menu-right-symbolic"
            } else {
                "menu-down-symbolic"
            }));
        }
    }
}

/// Draws the lines left of a name, which run below the arrow of each ancestor.
fn draw_lines(cr: &cairo::Context, height: i32, lines: &Lines) -> Result<(), cairo::Error> {
    cr.set_line_width(1.0);

    // In the middle of a pixel, so that lines are sharp.
    let line_x = |depth: usize| f64::from(depth as i32 * INDENT + EXPANDER_WIDTH / 2) + 0.5;
    let bottom = f64::from(height);
    let middle = f64::from(height / 2) + 0.5;
    let line = |x: f64, from: f64, to: f64| {
        cr.move_to(x, from);
        cr.line_to(x, to);
    };
    // Where lines from above end and lines to below start.
    let (above, below) = if lines.has_arrow {
        (middle - 6.0, middle + 6.0)
    } else {
        (middle, middle)
    };
    let depth = lines.continues.len().min(MAX_INDENTED_DEPTH);
    let start = f64::from(depth as i32 * INDENT);
    let name_start = start + f64::from(EXPANDER_WIDTH) - 4.0;

    if let Some((parent_continues, ancestors)) = lines.continues.split_last() {
        for (ancestor, continues) in ancestors.iter().enumerate().take(MAX_INDENTED_DEPTH) {
            if *continues {
                line(line_x(ancestor), 0.0, bottom);
            }
        }

        if lines.continues.len() <= MAX_INDENTED_DEPTH {
            let parent = line_x(depth - 1);
            line(parent, 0.0, if *parent_continues { bottom } else { middle });
            // Up to the arrow, or to the name if there's none.
            cr.move_to(parent, middle);
            cr.line_to(
                if lines.has_arrow {
                    start + 2.0
                } else {
                    name_start
                },
                middle,
            );
        } else {
            // There's no more room to indent, so this is straight below its parent's arrow.
            line(line_x(depth), 0.0, above);
            if !lines.has_arrow {
                cr.line_to(name_start, middle);
            }
            if *parent_continues {
                line(line_x(depth), below, bottom);
            }
        }
    }

    if lines.has_children {
        line(line_x(depth), below, bottom);
    }
    cr.stroke()
}

fn set_width(label: &gtk::Label, chars: i32) {
    label.set_width_chars(chars);
    label.set_max_width_chars(chars);
}

fn button_classes(selected: bool) -> &'static [&'static str] {
    if selected {
        &["ok-button-surface", "selected"]
    } else {
        &["ok-button-surface"]
    }
}

/// The start of the command line.
pub(super) fn short_command(process: &ProcessData) -> &str {
    let command = &process.command;
    match command.char_indices().nth(MAX_COMMAND_LENGTH) {
        Some((end, _)) => &command[..end],
        None => command,
    }
}

/// The table and the processes it shows.
///
/// The model only says how many rows there are. Their content is looked up by position, so
/// an update rewrites the few rows on screen and the view stays where it was scrolled to,
/// instead of following whichever process was at the top.
struct ProcessList {
    view: gtk::ColumnView,
    columns: Vec<(Column, gtk::ColumnViewColumn)>,
    positions: gio::ListStore,
    rows: RefCell<Vec<Row>>,
    tree: StdCell<bool>,
    cells: RefCell<Vec<Cell>>,
    on_expander_clicked: Box<dyn Fn(u32)>,
}

struct Cell {
    item: gtk::ColumnViewCell,
    column: Column,
    label: gtk::Label,
    /// Determines how wide the column is. Same as `label` except for names.
    sizer: gtk::Label,
    /// Only for names.
    branch: Option<Branch>,
}

/// What's around a name to show its place in the tree.
struct Branch {
    /// Indented by how deep the process is in the tree.
    content: gtk::Box,
    line_area: gtk::DrawingArea,
    lines: Rc<RefCell<Lines>>,
    /// Hides or shows the processes below.
    expander: gtk::Button,
}

impl ProcessList {
    fn new(
        sort: Sort,
        on_sort_changed: impl Fn() + 'static,
        on_clicked: impl Fn(ProcessData) + 'static,
        on_expander_clicked: impl Fn(u32) + 'static,
    ) -> Rc<Self> {
        let positions = gio::ListStore::new::<glib::BoxedAnyObject>();
        let view = gtk::ColumnView::new(Some(gtk::NoSelection::new(Some(positions.clone()))));
        view.add_css_class("processes-list");
        view.set_single_click_activate(true);
        view.set_reorderable(false);

        let columns = Column::ALL
            .map(|column| {
                let view_column = gtk::ColumnViewColumn::builder()
                    .title(column.title())
                    .expand(column.expands())
                    // Makes the header clickable. The sorting itself happens in `Sort`.
                    .sorter(&gtk::CustomSorter::new(|_, _| gtk::Ordering::Equal))
                    .build();
                view.append_column(&view_column);
                (column, view_column)
            })
            .into();

        let list = Rc::new(Self {
            view,
            columns,
            positions,
            rows: RefCell::default(),
            tree: StdCell::new(false),
            cells: RefCell::default(),
            on_expander_clicked: Box::new(on_expander_clicked),
        });
        for (column, view_column) in &list.columns {
            view_column.set_factory(Some(&list.cell_factory(*column)));
        }

        list.sort_by(sort);
        if let Some(sorter) = list.view.sorter() {
            sorter.connect_changed(move |_, _| on_sort_changed());
        }

        let weak = Rc::downgrade(&list);
        list.view.connect_activate(move |_, position| {
            let process = weak.upgrade().and_then(|list| {
                let rows = list.rows.borrow();
                Some(rows.get(position as usize)?.process.clone())
            });
            if let Some(process) = process {
                on_clicked(process);
            }
        });

        list
    }

    fn cell_factory(self: &Rc<Self>, column: Column) -> gtk::SignalListItemFactory {
        let factory = gtk::SignalListItemFactory::new();

        let weak = Rc::downgrade(self);
        factory.connect_setup(move |_, item| {
            let (Some(list), Some(item)) =
                (weak.upgrade(), item.downcast_ref::<gtk::ColumnViewCell>())
            else {
                return;
            };
            // The row is focusable already.
            item.set_focusable(false);
            let label = gtk::Label::builder()
                .css_classes(["label-small"])
                .xalign(0.0)
                .ellipsize(pango::EllipsizeMode::End)
                .single_line_mode(true)
                .build();
            let (sizer, branch) = if column == Column::Name {
                let (sizer, branch) = list.add_branch(item, &label);
                (sizer, Some(branch))
            } else {
                item.set_child(Some(&label));
                (label.clone(), None)
            };
            set_width(&sizer, column.width(list.tree.get()));
            sizer.set_margin_top(CELL_PADDING);
            sizer.set_margin_bottom(CELL_PADDING);
            list.cells.borrow_mut().push(Cell {
                item: item.clone(),
                column,
                label,
                sizer,
                branch,
            });
        });

        let weak = Rc::downgrade(self);
        factory.connect_bind(move |_, item| {
            let Some(list) = weak.upgrade() else {
                return;
            };
            let cells = list.cells.borrow();
            if let Some(cell) = cells.iter().find(|cell| cell.item == *item) {
                list.show_row(cell);
            }
        });

        let weak = Rc::downgrade(self);
        factory.connect_teardown(move |_, item| {
            if let Some(list) = weak.upgrade() {
                list.cells.borrow_mut().retain(|cell| cell.item != *item);
            }
        });

        factory
    }

    /// Puts a name in its cell, together with its arrow.
    fn add_branch(
        self: &Rc<Self>,
        item: &gtk::ColumnViewCell,
        label: &gtk::Label,
    ) -> (gtk::Label, Branch) {
        let expander = gtk::Button::builder()
            .css_classes(["processes-expander"])
            .focus_on_click(false)
            .child(&gtk::Image::new())
            .build();
        let weak = Rc::downgrade(self);
        let weak_item = item.downgrade();
        expander.connect_clicked(move |_| {
            let (Some(list), Some(item)) = (weak.upgrade(), weak_item.upgrade()) else {
                return;
            };
            let pid = list
                .rows
                .borrow()
                .get(item.position() as usize)
                .map(|row| row.process.pid);
            if let Some(pid) = pid {
                (list.on_expander_clicked)(pid);
            }
        });

        label.set_hexpand(true);
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        content.append(&expander);
        content.append(label);

        // Overlays aren't measured, so the indentation doesn't change the column's width.
        let sizer = gtk::Label::builder().css_classes(["label-small"]).build();
        let overlay = gtk::Overlay::builder().child(&sizer).build();

        let lines: Rc<RefCell<Lines>> = Rc::default();
        let line_area = gtk::DrawingArea::builder()
            .css_classes(["processes-tree-lines"])
            .can_target(false)
            .build();
        let drawn_lines = lines.clone();
        line_area.set_draw_func(move |area, cr, _, height| {
            let color = area.color();
            cr.set_source_rgba(
                color.red().into(),
                color.green().into(),
                color.blue().into(),
                color.alpha().into(),
            );
            if let Err(err) = draw_lines(cr, height, &drawn_lines.borrow()) {
                warn!(error = %err, "cannot draw the lines of the process tree");
            }
        });
        overlay.add_overlay(&line_area);
        overlay.add_overlay(&content);
        item.set_child(Some(&overlay));

        let branch = Branch {
            content,
            line_area,
            lines,
            expander,
        };
        (sizer, branch)
    }

    /// What the headers say to sort by.
    fn sort(&self) -> Option<Sort> {
        let sorter = self.view.sorter().and_downcast::<gtk::ColumnViewSorter>()?;
        let sorted = sorter.primary_sort_column()?;
        let (column, _) = self.columns.iter().find(|(_, other)| *other == sorted)?;
        Some(Sort {
            column: *column,
            descending: sorter.primary_sort_order() == gtk::SortType::Descending,
        })
    }

    fn sort_by(&self, sort: Sort) {
        let column = self
            .columns
            .iter()
            .find(|(column, _)| *column == sort.column);
        let direction = if sort.descending {
            gtk::SortType::Descending
        } else {
            gtk::SortType::Ascending
        };
        self.view
            .sort_by_column(column.map(|(_, view_column)| view_column), direction);
    }

    fn is_empty(&self) -> bool {
        self.positions.n_items() == 0
    }

    /// Makes room for a tree. The columns take up the same space in total.
    fn set_tree(&self, tree: bool) {
        self.tree.set(tree);
        for cell in self.cells.borrow().iter() {
            set_width(&cell.sizer, cell.column.width(tree));
        }
    }

    fn set_rows(&self, rows: Vec<Row>) {
        let old_count = self.positions.n_items();
        let count = rows.len() as u32;
        self.rows.replace(rows);

        if count > old_count {
            let added: Vec<_> = (old_count..count)
                .map(|_| glib::BoxedAnyObject::new(()))
                .collect();
            self.positions.splice(old_count, 0, &added);
        } else if count < old_count {
            self.positions
                .splice(count, old_count - count, &[] as &[glib::BoxedAnyObject]);
        }

        for cell in self.cells.borrow().iter() {
            self.show_row(cell);
        }
    }

    fn show_row(&self, cell: &Cell) {
        // Cells that aren't in use have an invalid position.
        let rows = self.rows.borrow();
        let Some(row) = rows.get(cell.item.position() as usize) else {
            return;
        };
        let text = cell.column.text(row);

        // These can be too long for their column. Setting the same tooltip again would
        // make it flicker while it's open.
        if matches!(cell.column, Column::Name | Column::User | Column::Command)
            && cell.label.tooltip_text().unwrap_or_default() != text
        {
            cell.label
                .set_tooltip_text(Some(text.as_str()).filter(|text| !text.is_empty()));
        }
        cell.label.set_label(&text);
        if let Some(branch) = &cell.branch {
            branch.show(row, self.tree.get());
        }
        cell.label.set_css_classes(if row.matches {
            &["label-small"]
        } else {
            &["label-small-variant"]
        });
    }

    fn scroll_to_top(&self) {
        if self.positions.n_items() > 0 {
            self.view
                .scroll_to(0, None, gtk::ListScrollFlags::NONE, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wayle_sysinfo::types::ProcessState;

    fn process(pid: u32, name: &str, cpu_percent: f32, memory_bytes: u64) -> ProcessData {
        ProcessData {
            pid,
            parent_pid: None,
            name: name.to_string(),
            command: String::new(),
            user: String::new(),
            state: ProcessState::Sleeping,
            start_time: 0,
            memory_bytes,
            cpu_percent,
        }
    }

    fn sorted_pids(column: Column, descending: bool) -> Vec<u32> {
        let sort = Sort { column, descending };
        let mut processes = [
            process(1, "b", 0.0, 10),
            process(2, "C", 5.0, 20),
            process(3, "a", 0.0, 30),
        ];
        let mut usage = SteadyUsage::default();
        usage.update(&processes);
        processes.sort_by(|a, b| sort.compare(a, b, &usage));
        processes.iter().map(|p| p.pid).collect()
    }

    #[test]
    fn sorts_by_column_and_then_by_memory() {
        assert_eq!(sorted_pids(Column::Cpu, true), [2, 3, 1]);
        assert_eq!(sorted_pids(Column::Cpu, false), [3, 1, 2]);
        assert_eq!(sorted_pids(Column::Name, false), [3, 1, 2]);
        assert_eq!(sorted_pids(Column::Name, true), [2, 1, 3]);
        assert_eq!(sorted_pids(Column::User, true), [3, 2, 1]);
    }

    #[test]
    fn rows_only_move_when_usage_really_changes() {
        let sort = Sort {
            column: Column::Cpu,
            descending: true,
        };
        let mut usage = SteadyUsage::default();
        let mut order = |cpu: [f32; 3]| {
            let mut processes = [
                process(1, "a", cpu[0], 1000),
                process(2, "b", cpu[1], 1000),
                process(3, "c", cpu[2], 1000),
            ];
            usage.update(&processes);
            processes.sort_by(|a, b| sort.compare(a, b, &usage));
            processes.map(|p| p.pid)
        };
        assert_eq!(order([0.08, 0.06, 0.03]), [1, 2, 3]);
        assert_eq!(order([0.03, 0.05, 0.08]), [1, 2, 3]);
        assert_eq!(order([0.0, 0.08, 0.06]), [1, 2, 3]);
        // A busy process moves up right away, and back down when it's done.
        assert_eq!(order([0.0, 0.06, 30.0]), [3, 1, 2]);
        for _ in 0..20 {
            order([5.0, 0.05, 0.0]);
        }
        assert_eq!(order([5.0, 0.05, 0.0])[0], 1);
    }

    #[test]
    fn long_commands_are_cut_between_characters() {
        let mut process = process(1, "a", 0.0, 0);
        process.command = "é".repeat(MAX_COMMAND_LENGTH + 5);
        assert_eq!(short_command(&process).chars().count(), MAX_COMMAND_LENGTH);
        process.command = "sh".to_string();
        assert_eq!(short_command(&process), "sh");
    }
}
