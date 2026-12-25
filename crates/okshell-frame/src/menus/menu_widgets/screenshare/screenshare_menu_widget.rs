use crate::common_widgets::big_button::BigButton;
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use okshell_i18n::t;
use okshell_screenshare::{ShareRequest, ShareSelection, ShareWindow};
use okshell_screenshot::{ScreenSelectAreaRequest, ScreenSelection, select_screen};
use okshell_services::compositor_service;
use relm4::gtk::prelude::*;
use relm4::gtk::{gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, RelmWidgetExt, gtk};

type Reply = tokio::sync::oneshot::Sender<String>;

#[derive(Debug, Clone)]
pub(crate) struct Program {
    pub name: String,
    pub windows: Vec<ShareWindow>,
}

#[derive(Debug)]
pub(crate) struct ScreenshareMenuWidgetModel {
    request: ShareRequest,
    /// Dropping it tells the portal that the user cancelled.
    reply: Option<Reply>,
    is_revealed: bool,
}

#[derive(Debug)]
pub(crate) enum ScreenshareMenuWidgetInput {
    ParentRevealChanged(bool),
    SetReply(Reply, String),
    Cancel,
    WindowClicked(String),
    MonitorClicked,
    AreaClicked,
    WorkspaceClicked,
}

#[derive(Debug)]
pub(crate) enum ScreenshareMenuWidgetOutput {
    CloseMenu,
}

pub(crate) struct ScreenshareMenuWidgetInit {}

#[derive(Debug)]
pub(crate) enum ScreenshareMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for ScreenshareMenuWidgetModel {
    type CommandOutput = ScreenshareMenuWidgetCommandOutput;
    type Input = ScreenshareMenuWidgetInput;
    type Output = ScreenshareMenuWidgetOutput;
    type Init = ScreenshareMenuWidgetInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "screen-share-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 12,

            gtk::Label {
                add_css_class: "label-xl-bold-variant",
                set_label: &t!("screenshare-choose-what-to-share"),
            },

            gtk::Box {
                add_css_class: "big-button-row",
                set_focusable: true,
                set_orientation: gtk::Orientation::Horizontal,
                set_homogeneous: true,
                set_hexpand: true,
                set_spacing: 8,
                #[watch]
                set_visible: model.request.monitors
                    || model.request.regions
                    || model.request.workspaces,

                #[template]
                #[name = "monitor_button"]
                BigButton {
                    #[watch]
                    set_visible: model.request.monitors,
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshareMenuWidgetInput::MonitorClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-monitor-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-monitor"),
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_visible: model.request.regions,
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshareMenuWidgetInput::AreaClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-area-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("common-area"),
                    },
                },

                #[template]
                BigButton {
                    #[watch]
                    set_visible: model.request.workspaces,
                    connect_clicked[sender] => move |_| {
                        sender.input(ScreenshareMenuWidgetInput::WorkspaceClicked);
                    },

                    #[template_child]
                    icon {
                        set_icon_name: Some("screenshot-all-symbolic"),
                    },
                    #[template_child]
                    label {
                        set_label: &t!("screenshare-workspace"),
                    },
                },
            },

            #[name = "programs_box"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 12,
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let key_controller = gtk::EventControllerKey::new();
        let sender_clone = sender.clone();
        key_controller.connect_key_pressed(move |_, key, _, _| match key {
            gdk::Key::Escape => {
                sender_clone.input(ScreenshareMenuWidgetInput::Cancel);
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        });

        let model = ScreenshareMenuWidgetModel {
            request: ShareRequest::default(),
            reply: None,
            is_revealed: false,
        };

        let widgets = view_output!();

        widgets.root.add_controller(key_controller);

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
            ScreenshareMenuWidgetInput::ParentRevealChanged(revealed) => {
                // If state is changing from hidden to revealed
                if revealed && !self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::Exclusive);
                        if self.request.monitors {
                            widgets.monitor_button.grab_focus();
                        } else {
                            widgets.root.child_focus(gtk::DirectionType::TabForward);
                        }
                    }
                // if state is change from revealed to hidden
                } else if !revealed && self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::None);
                    }
                    // Closed without choosing anything.
                    self.reply = None;
                }
                self.is_revealed = revealed;
            }
            ScreenshareMenuWidgetInput::SetReply(reply, payload) => {
                match serde_json::from_str(&payload) {
                    Ok(request) => {
                        self.request = request;
                        self.reply = Some(reply);
                    }
                    Err(e) => {
                        eprintln!("Invalid screen share request: {e}");
                        self.request = ShareRequest::default();
                        self.reply = None;
                    }
                }
                add_app_ids(&mut self.request.windows);
                let programs = group_by_app(self.request.windows.clone());
                rebuild_programs_list(&widgets.programs_box, &programs, &sender);
            }
            ScreenshareMenuWidgetInput::Cancel => {
                self.reply = None;
                let _ = sender.output(ScreenshareMenuWidgetOutput::CloseMenu);
            }
            ScreenshareMenuWidgetInput::WindowClicked(id) => {
                if let Some(reply) = self.reply.take() {
                    send_selection(reply, &ShareSelection::Window { id });
                }
                let _ = sender.output(ScreenshareMenuWidgetOutput::CloseMenu);
            }
            ScreenshareMenuWidgetInput::MonitorClicked => {
                self.select_on_screen(
                    ScreenSelectAreaRequest::SelectMonitor {
                        auto_select_when_only_one_monitor: true,
                    },
                    &sender,
                    to_share_selection,
                );
            }
            ScreenshareMenuWidgetInput::AreaClicked => {
                self.select_on_screen(
                    ScreenSelectAreaRequest::SelectRegion,
                    &sender,
                    to_share_selection,
                );
            }
            ScreenshareMenuWidgetInput::WorkspaceClicked => {
                self.select_on_screen(
                    ScreenSelectAreaRequest::SelectMonitor {
                        auto_select_when_only_one_monitor: false,
                    },
                    &sender,
                    |selection| match selection {
                        ScreenSelection::Monitor(output) => compositor_service()
                            .active_workspace_on(&output)
                            .map(|workspace| ShareSelection::Workspace {
                                name: workspace.name,
                            }),
                        _ => None,
                    },
                );
            }
        }
        self.update_view(widgets, sender);
    }
}

impl ScreenshareMenuWidgetModel {
    /// Closes the menu, and lets the user choose something on the screen.
    fn select_on_screen(
        &mut self,
        request: ScreenSelectAreaRequest,
        sender: &ComponentSender<Self>,
        convert: impl FnOnce(ScreenSelection) -> Option<ShareSelection> + Send + 'static,
    ) {
        // Taking the reply keeps the menu closing from cancelling it. It also
        // keeps the choice from answering a request that arrives meanwhile.
        let reply = self.reply.take();
        let _ = sender.output(ScreenshareMenuWidgetOutput::CloseMenu);
        let Some(reply) = reply else {
            return;
        };
        select_screen(request, move |result| match result.map(convert) {
            Ok(Some(selection)) => send_selection(reply, &selection),
            Ok(None) => eprintln!("Selection failed"),
            Err(e) => eprintln!("Selection failed: {e}"),
        });
    }
}

fn send_selection(reply: Reply, selection: &ShareSelection) {
    match serde_json::to_string(selection) {
        Ok(selection) => {
            let _ = reply.send(selection);
        }
        Err(e) => eprintln!("Failed to send the selection: {e}"),
    }
}

fn to_share_selection(selection: ScreenSelection) -> Option<ShareSelection> {
    Some(match selection {
        ScreenSelection::Monitor(output) => ShareSelection::Monitor { output },
        ScreenSelection::Region(region) => ShareSelection::Region {
            output: region.output,
            x: region.x,
            y: region.y,
            width: region.width,
            height: region.height,
        },
        ScreenSelection::Workspace(name) => ShareSelection::Workspace { name },
    })
}

/// Fills in the apps of windows if the portal didn't say.
fn add_app_ids(windows: &mut [ShareWindow]) {
    if windows.iter().all(|window| !window.app_id.is_empty()) {
        return;
    }
    let open = compositor_service().windows();
    for window in windows.iter_mut().filter(|w| w.app_id.is_empty()) {
        let found = open
            .iter()
            .find(|w| w.toplevel_id.as_ref() == Some(&window.id));
        if let Some(found) = found {
            window.app_id = found.app_id.clone();
        }
    }
}

fn rebuild_programs_list(
    programs_box: &gtk::Box,
    programs: &[Program],
    sender: &ComponentSender<ScreenshareMenuWidgetModel>,
) {
    while let Some(child) = programs_box.first_child() {
        programs_box.remove(&child);
    }

    for program in programs {
        let program_box = gtk::Box::new(gtk::Orientation::Vertical, 6);
        program_box.add_css_class("border-surface");
        program_box.add_css_class("padding-md");

        // Header label
        if !program.name.is_empty() {
            let label = gtk::Label::new(Some(&truncate(&program.name, 30)));
            label.add_css_class("label-large-bold");
            label.set_halign(gtk::Align::Center);
            program_box.append(&label);
        }

        // Window buttons
        for window in &program.windows {
            let button = gtk::Button::new();
            let button_label = gtk::Label::new(Some(&window.title));
            button_label.add_css_class("label-small");
            button_label.set_halign(gtk::Align::Fill);
            button_label.set_xalign(0.0);
            button_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            button_label.set_hexpand(true);
            button.add_css_class("ok-button-surface");
            button.set_hexpand(true);
            button.set_child(Some(&button_label));

            let window_id = window.id.clone();
            let sender_clone = sender.clone();
            button.connect_clicked(move |_| {
                sender_clone.input(ScreenshareMenuWidgetInput::WindowClicked(window_id.clone()));
            });

            program_box.append(&button);
        }

        programs_box.append(&program_box);
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        s.chars().take(max).collect::<String>() + "…"
    } else {
        s.to_string()
    }
}

fn group_by_app(windows: Vec<ShareWindow>) -> Vec<Program> {
    let mut grouped: Vec<Program> = Vec::new();

    for window in windows {
        if let Some(group) = grouped.iter_mut().find(|g| g.name == window.app_id) {
            group.windows.push(window);
        } else {
            grouped.push(Program {
                name: window.app_id.clone(),
                windows: vec![window],
            });
        }
    }

    grouped.sort_by(|a, b| a.name.cmp(&b.name));

    for program in &mut grouped {
        program.windows.sort_by(|a, b| a.title.cmp(&b.title));
    }

    grouped
}
