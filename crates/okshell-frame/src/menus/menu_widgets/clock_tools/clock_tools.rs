use super::clock_page::{ClockPageInit, ClockPageModel};
use super::stopwatch_page::{StopwatchPageInit, StopwatchPageModel};
use super::timer_page::{TimerPageInit, TimerPageModel};
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use okshell_common::scoped_effects::EffectScope;
use okshell_i18n::t;
use okshell_timers::{ClockTool, set_last_tool, timers_state};
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::{self, prelude::*};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt,
};

const TOOLS: [ClockTool; 3] = [ClockTool::Clock, ClockTool::Timer, ClockTool::Stopwatch];

/// A clock, timer and stopwatch in one widget, switched with a row of tabs.
pub(crate) struct ClockToolsModel {
    tool: ClockTool,
    is_revealed: bool,
    tabs: Vec<Tab>,
    _clock_page: Controller<ClockPageModel>,
    _timer_page: Controller<TimerPageModel>,
    _stopwatch_page: Controller<StopwatchPageModel>,
    _effects: EffectScope,
}

struct Tab {
    tool: ClockTool,
    button: gtk::Button,
    /// Shown while the tool is running.
    dot: gtk::Box,
}

#[derive(Debug)]
pub(crate) enum ClockToolsInput {
    ParentRevealChanged(bool),
    TabClicked(ClockTool),
    TimersEffect,
}

#[derive(Debug)]
pub(crate) enum ClockToolsOutput {}

pub(crate) struct ClockToolsInit {}

#[relm4::component(pub)]
impl Component for ClockToolsModel {
    type CommandOutput = ();
    type Input = ClockToolsInput;
    type Output = ClockToolsOutput;
    type Init = ClockToolsInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "clock-tools-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,
            set_hexpand: true,

            #[name = "tab_row"]
            gtk::Box {
                set_halign: gtk::Align::Center,
                set_spacing: 8,
            },

            gtk::Label {
                add_css_class: "label-small-bold-variant",
                #[watch]
                set_label: &tool_name(model.tool),
            },

            #[name = "stack"]
            gtk::Stack {
                set_transition_type: gtk::StackTransitionType::Crossfade,
                set_transition_duration: 200,
                set_hexpand: true,
                // Follow the height of the current page.
                set_vhomogeneous: false,
                set_interpolate_size: true,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let clock_page = ClockPageModel::builder().launch(ClockPageInit {}).detach();
        let timer_page = TimerPageModel::builder().launch(TimerPageInit {}).detach();
        let stopwatch_page = StopwatchPageModel::builder()
            .launch(StopwatchPageInit {})
            .detach();

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            timers_state().get();
            sender_clone.input(ClockToolsInput::TimersEffect);
        });

        let tabs = TOOLS.map(|tool| build_tab(tool, &sender)).into();

        let model = ClockToolsModel {
            tool: timers_state().get_untracked().tool_to_show(),
            is_revealed: false,
            tabs,
            _clock_page: clock_page,
            _timer_page: timer_page,
            _stopwatch_page: stopwatch_page,
            _effects: effects,
        };

        let widgets = view_output!();

        for tab in &model.tabs {
            let overlay = gtk::Overlay::builder().child(&tab.button).build();
            overlay.add_overlay(&tab.dot);
            widgets.tab_row.append(&overlay);

            let page: &gtk::Widget = match tab.tool {
                ClockTool::Clock => model._clock_page.widget().upcast_ref(),
                ClockTool::Timer => model._timer_page.widget().upcast_ref(),
                ClockTool::Stopwatch => model._stopwatch_page.widget().upcast_ref(),
            };
            widgets.stack.add_named(page, Some(stack_name(tab.tool)));
        }
        model.show_state(&widgets.stack);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            ClockToolsInput::ParentRevealChanged(revealed) => {
                if revealed != self.is_revealed {
                    self.is_revealed = revealed;
                    if revealed {
                        self.tool = timers_state().get_untracked().tool_to_show();
                    }
                    set_keyboard_input(root, revealed);
                }
            }
            ClockToolsInput::TabClicked(tool) => {
                self.tool = tool;
                set_last_tool(tool);
            }
            ClockToolsInput::TimersEffect => {}
        }

        self.show_state(&widgets.stack);
        self.update_view(widgets, sender);
    }
}

impl ClockToolsModel {
    fn show_state(&self, stack: &gtk::Stack) {
        let state = timers_state().get_untracked();
        for tab in &self.tabs {
            tab.button
                .set_class_active("selected", tab.tool == self.tool);
            tab.dot.set_visible(state.is_running(tab.tool));
        }
        stack.set_visible_child_name(stack_name(self.tool));
    }
}

/// Lets times be typed into the timer fields. Leaves the mode alone when
/// another widget in the same menu has asked for something else.
fn set_keyboard_input(root: &gtk::Box, enabled: bool) {
    let Some(window) = root.toplevel_window() else {
        return;
    };
    match (enabled, window.keyboard_mode()) {
        (true, KeyboardMode::None) => window.set_keyboard_mode(KeyboardMode::OnDemand),
        (false, KeyboardMode::OnDemand) => window.set_keyboard_mode(KeyboardMode::None),
        _ => {}
    }
}

fn build_tab(tool: ClockTool, sender: &ComponentSender<ClockToolsModel>) -> Tab {
    let button = gtk::Button::builder()
        .child(&gtk::Image::from_icon_name(icon_name(tool)))
        .tooltip_text(tool_name(tool))
        .build();
    button.add_css_class("ok-button-surface");
    button.add_css_class("ok-button-medium");
    let sender = sender.clone();
    button.connect_clicked(move |_| sender.input(ClockToolsInput::TabClicked(tool)));

    let dot = gtk::Box::builder()
        .halign(gtk::Align::End)
        .valign(gtk::Align::Start)
        .can_target(false)
        .build();
    dot.add_css_class("clock-tools-running-dot");

    Tab { tool, button, dot }
}

fn icon_name(tool: ClockTool) -> &'static str {
    match tool {
        ClockTool::Clock => "clock-symbolic",
        ClockTool::Timer => "hourglass-symbolic",
        ClockTool::Stopwatch => "stopwatch-symbolic",
    }
}

fn stack_name(tool: ClockTool) -> &'static str {
    match tool {
        ClockTool::Clock => "clock",
        ClockTool::Timer => "timer",
        ClockTool::Stopwatch => "stopwatch",
    }
}

fn tool_name(tool: ClockTool) -> String {
    match tool {
        ClockTool::Clock => t!("clock-tools-clock"),
        ClockTool::Timer => t!("clock-tools-timer"),
        ClockTool::Stopwatch => t!("clock-tools-stopwatch"),
    }
}
