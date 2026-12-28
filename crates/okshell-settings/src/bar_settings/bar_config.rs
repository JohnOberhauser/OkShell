//! Settings for one bar (top, bottom, left or right). All four bars share this
//! component; `BarEdge` picks which part of the config it reads and writes.

use crate::bar_settings::bar_widget_section::{
    BarSection, WidgetSectionInit, WidgetSectionInput, WidgetSectionModel, WidgetSectionOutput,
};
use crate::settings_navigator::SettingsNavigator;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::shell_commands::{ShellCommand, send_shell_command};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::bars::{
    BarStyle, BarWidget, BarsStoreFields, HorizontalBarStoreFields, VerticalBarStoreFields,
};
use okshell_config::schema::config::ConfigStoreFields;
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl BarEdge {
    pub fn title(self) -> String {
        match self {
            BarEdge::Top => t!("bar-top-bar"),
            BarEdge::Bottom => t!("bar-bottom-bar"),
            BarEdge::Left => t!("bar-left-bar"),
            BarEdge::Right => t!("bar-right-bar"),
        }
    }

    fn toggle_command(self) -> ShellCommand {
        match self {
            BarEdge::Top => ShellCommand::BarToggleTop,
            BarEdge::Bottom => ShellCommand::BarToggleBottom,
            BarEdge::Left => ShellCommand::BarToggleLeft,
            BarEdge::Right => ShellCommand::BarToggleRight,
        }
    }

    fn is_horizontal(self) -> bool {
        matches!(self, BarEdge::Top | BarEdge::Bottom)
    }

    fn min_size_title(self) -> String {
        if self.is_horizontal() {
            t!("bar-minimum-height")
        } else {
            t!("bar-minimum-width")
        }
    }

    /// Horizontal bars read left/center/right, vertical bars top/center/bottom.
    fn section_title(self, section: BarSection) -> String {
        match (self.is_horizontal(), section) {
            (_, BarSection::Center) => t!("bar-section-center"),
            (true, BarSection::Start) => t!("bar-section-left"),
            (true, BarSection::End) => t!("bar-section-right"),
            (false, BarSection::Start) => t!("bar-section-top"),
            (false, BarSection::End) => t!("bar-section-bottom"),
        }
    }
}

// ── Config access ────────────────────────────────────────────────────────────

/// `.get()` inside effects (tracked), `.get_untracked()` for initial values.
macro_rules! read {
    ($field:expr, $tracked:expr) => {
        if $tracked {
            $field.get()
        } else {
            $field.get_untracked()
        }
    };
}

fn read_min_size(edge: BarEdge, tracked: bool) -> i32 {
    let bars = config_manager().config().bars();
    match edge {
        BarEdge::Top => read!(bars.top_bar().minimum_height(), tracked),
        BarEdge::Bottom => read!(bars.bottom_bar().minimum_height(), tracked),
        BarEdge::Left => read!(bars.left_bar().minimum_width(), tracked),
        BarEdge::Right => read!(bars.right_bar().minimum_width(), tracked),
    }
}

fn read_reveal_by_default(edge: BarEdge, tracked: bool) -> bool {
    let bars = config_manager().config().bars();
    match edge {
        BarEdge::Top => read!(bars.top_bar().reveal_by_default(), tracked),
        BarEdge::Bottom => read!(bars.bottom_bar().reveal_by_default(), tracked),
        BarEdge::Left => read!(bars.left_bar().reveal_by_default(), tracked),
        BarEdge::Right => read!(bars.right_bar().reveal_by_default(), tracked),
    }
}

fn read_style(edge: BarEdge, tracked: bool) -> BarStyle {
    let bars = config_manager().config().bars();
    match edge {
        BarEdge::Top => read!(bars.top_bar().style(), tracked),
        BarEdge::Bottom => read!(bars.bottom_bar().style(), tracked),
        BarEdge::Left => read!(bars.left_bar().style(), tracked),
        BarEdge::Right => read!(bars.right_bar().style(), tracked),
    }
}

fn read_widgets(edge: BarEdge, section: BarSection, tracked: bool) -> Vec<BarWidget> {
    let bars = config_manager().config().bars();
    match edge {
        BarEdge::Top => {
            let bar = bars.top_bar();
            match section {
                BarSection::Start => read!(bar.left_widgets(), tracked),
                BarSection::Center => read!(bar.center_widgets(), tracked),
                BarSection::End => read!(bar.right_widgets(), tracked),
            }
        }
        BarEdge::Bottom => {
            let bar = bars.bottom_bar();
            match section {
                BarSection::Start => read!(bar.left_widgets(), tracked),
                BarSection::Center => read!(bar.center_widgets(), tracked),
                BarSection::End => read!(bar.right_widgets(), tracked),
            }
        }
        BarEdge::Left => {
            let bar = bars.left_bar();
            match section {
                BarSection::Start => read!(bar.top_widgets(), tracked),
                BarSection::Center => read!(bar.center_widgets(), tracked),
                BarSection::End => read!(bar.bottom_widgets(), tracked),
            }
        }
        BarEdge::Right => {
            let bar = bars.right_bar();
            match section {
                BarSection::Start => read!(bar.top_widgets(), tracked),
                BarSection::Center => read!(bar.center_widgets(), tracked),
                BarSection::End => read!(bar.bottom_widgets(), tracked),
            }
        }
    }
}

fn write_min_size(edge: BarEdge, value: i32) {
    config_manager().update_config(move |config| {
        let bars = &mut config.bars;
        match edge {
            BarEdge::Top => bars.top_bar.minimum_height = value,
            BarEdge::Bottom => bars.bottom_bar.minimum_height = value,
            BarEdge::Left => bars.left_bar.minimum_width = value,
            BarEdge::Right => bars.right_bar.minimum_width = value,
        }
    });
}

fn write_reveal_by_default(edge: BarEdge, value: bool) {
    config_manager().update_config(move |config| {
        let bars = &mut config.bars;
        match edge {
            BarEdge::Top => bars.top_bar.reveal_by_default = value,
            BarEdge::Bottom => bars.bottom_bar.reveal_by_default = value,
            BarEdge::Left => bars.left_bar.reveal_by_default = value,
            BarEdge::Right => bars.right_bar.reveal_by_default = value,
        }
    });
}

fn write_style(edge: BarEdge, value: BarStyle) {
    config_manager().update_config(move |config| {
        let bars = &mut config.bars;
        match edge {
            BarEdge::Top => bars.top_bar.style = value,
            BarEdge::Bottom => bars.bottom_bar.style = value,
            BarEdge::Left => bars.left_bar.style = value,
            BarEdge::Right => bars.right_bar.style = value,
        }
    });
}

fn write_widgets(edge: BarEdge, section: BarSection, widgets: Vec<BarWidget>) {
    config_manager().update_config(move |config| {
        let bars = &mut config.bars;
        let slot = match (edge, section) {
            (BarEdge::Top, BarSection::Start) => &mut bars.top_bar.left_widgets,
            (BarEdge::Top, BarSection::Center) => &mut bars.top_bar.center_widgets,
            (BarEdge::Top, BarSection::End) => &mut bars.top_bar.right_widgets,
            (BarEdge::Bottom, BarSection::Start) => &mut bars.bottom_bar.left_widgets,
            (BarEdge::Bottom, BarSection::Center) => &mut bars.bottom_bar.center_widgets,
            (BarEdge::Bottom, BarSection::End) => &mut bars.bottom_bar.right_widgets,
            (BarEdge::Left, BarSection::Start) => &mut bars.left_bar.top_widgets,
            (BarEdge::Left, BarSection::Center) => &mut bars.left_bar.center_widgets,
            (BarEdge::Left, BarSection::End) => &mut bars.left_bar.bottom_widgets,
            (BarEdge::Right, BarSection::Start) => &mut bars.right_bar.top_widgets,
            (BarEdge::Right, BarSection::Center) => &mut bars.right_bar.center_widgets,
            (BarEdge::Right, BarSection::End) => &mut bars.right_bar.bottom_widgets,
        };
        *slot = widgets;
    });
}

// ── Component ────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub(crate) struct BarConfigModel {
    edge: BarEdge,
    min_size: i32,
    reveal_by_default: bool,
    style: BarStyle,
    start: Controller<WidgetSectionModel>,
    center: Controller<WidgetSectionModel>,
    end: Controller<WidgetSectionModel>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum BarConfigInput {
    ToggleClicked,
    MinSizeChanged(i32),
    RevealByDefaultChanged(bool),
    StyleChanged(BarStyle),
    SectionChanged(BarSection, Vec<BarWidget>),

    MinSizeEffect(i32),
    RevealByDefaultEffect(bool),
    StyleEffect(BarStyle),
    SectionEffect(BarSection, Vec<BarWidget>),
}

pub(crate) struct BarConfigInit {
    pub edge: BarEdge,
    pub navigator: SettingsNavigator,
}

#[relm4::component(pub(crate))]
impl Component for BarConfigModel {
    type CommandOutput = ();
    type Input = BarConfigInput;
    type Output = ();
    type Init = BarConfigInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &model.edge.title(),
                    set_halign: gtk::Align::Start,
                },

                gtk::Box {
                    add_css_class: "settings-group",
                    set_orientation: gtk::Orientation::Vertical,

                    gtk::Box {
                        add_css_class: "settings-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &t!("bar-show-or-hide"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("bar-show-or-hide-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                            set_label: &t!("bar-toggle-button"),
                            set_valign: gtk::Align::Center,
                            connect_clicked[sender] => move |_| {
                                sender.input(BarConfigInput::ToggleClicked);
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "settings-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &t!("bar-style"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("bar-style-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&BarStyle::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(style_handler)]
                            set_selected: model.style.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(BarConfigInput::StyleChanged(BarStyle::from_index(dd.selected())));
                            } @style_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "settings-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &model.edge.min_size_title(),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("common-in-pixels"),
                                set_halign: gtk::Align::Start,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 500.0),
                            set_increments: (1.0, 10.0),
                            #[watch]
                            #[block_signal(min_size_handler)]
                            set_value: model.min_size as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(BarConfigInput::MinSizeChanged(s.value() as i32));
                            } @min_size_handler,
                        },
                    },

                    gtk::Box {
                        add_css_class: "settings-row",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 16,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_hexpand: true,
                            set_valign: gtk::Align::Center,

                            gtk::Label {
                                set_css_classes: &["label-medium", "settings-row-title"],
                                set_label: &t!("bar-reveal-by-default"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("bar-reveal-by-default-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(reveal_handler)]
                            set_active: model.reveal_by_default,
                            connect_state_set[sender] => move |_, enabled| {
                                sender.input(BarConfigInput::RevealByDefaultChanged(enabled));
                                glib::Propagation::Proceed
                            } @reveal_handler,
                        },
                    },
                },
            },

            model.start.widget().clone() {},
            model.center.widget().clone() {},
            model.end.widget().clone() {},
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let edge = params.edge;
        let mut effects = EffectScope::new();

        let s = sender.clone();
        effects.push(move |_| {
            s.input(BarConfigInput::MinSizeEffect(read_min_size(edge, true)));
        });

        let s = sender.clone();
        effects.push(move |_| {
            s.input(BarConfigInput::RevealByDefaultEffect(
                read_reveal_by_default(edge, true),
            ));
        });

        let s = sender.clone();
        effects.push(move |_| {
            s.input(BarConfigInput::StyleEffect(read_style(edge, true)));
        });

        for section in [BarSection::Start, BarSection::Center, BarSection::End] {
            let s = sender.clone();
            effects.push(move |_| {
                s.input(BarConfigInput::SectionEffect(
                    section,
                    read_widgets(edge, section, true),
                ));
            });
        }

        let launch_section = |section: BarSection| {
            WidgetSectionModel::builder()
                .launch(WidgetSectionInit {
                    title: edge.section_title(section),
                    context: t!(
                        "common-breadcrumb",
                        parent = edge.title(),
                        child = edge.section_title(section)
                    ),
                    widgets: read_widgets(edge, section, false),
                    navigator: params.navigator.clone(),
                })
                .forward(sender.input_sender(), move |msg| match msg {
                    WidgetSectionOutput::Changed(widgets) => {
                        BarConfigInput::SectionChanged(section, widgets)
                    }
                })
        };

        let model = BarConfigModel {
            edge,
            min_size: read_min_size(edge, false),
            reveal_by_default: read_reveal_by_default(edge, false),
            style: read_style(edge, false),
            start: launch_section(BarSection::Start),
            center: launch_section(BarSection::Center),
            end: launch_section(BarSection::End),
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            BarConfigInput::ToggleClicked => {
                send_shell_command(self.edge.toggle_command());
            }
            BarConfigInput::MinSizeChanged(value) => {
                self.min_size = value;
                write_min_size(self.edge, value);
            }
            BarConfigInput::RevealByDefaultChanged(value) => {
                self.reveal_by_default = value;
                write_reveal_by_default(self.edge, value);
            }
            BarConfigInput::StyleChanged(value) => {
                self.style = value;
                write_style(self.edge, value);
            }
            BarConfigInput::SectionChanged(section, widgets) => {
                write_widgets(self.edge, section, widgets);
            }
            BarConfigInput::MinSizeEffect(value) => {
                self.min_size = value;
            }
            BarConfigInput::RevealByDefaultEffect(value) => {
                self.reveal_by_default = value;
            }
            BarConfigInput::StyleEffect(value) => {
                self.style = value;
            }
            BarConfigInput::SectionEffect(section, widgets) => {
                self.section(section)
                    .emit(WidgetSectionInput::SetWidgetsEffect(widgets));
            }
        }
    }
}

impl BarConfigModel {
    fn section(&self, section: BarSection) -> &Controller<WidgetSectionModel> {
        match section {
            BarSection::Start => &self.start,
            BarSection::Center => &self.center,
            BarSection::End => &self.end,
        }
    }
}
