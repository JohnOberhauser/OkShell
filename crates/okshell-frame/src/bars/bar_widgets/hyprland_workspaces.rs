use crate::bars::bar_widgets::hyprland_workspace::{
    HyprlandWorkspaceInit, HyprlandWorkspaceInput, HyprlandWorkspaceModel,
};
use futures::StreamExt;
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_common::dynamic_box::simple_widget_controller::SimpleWidgetController;
use okshell_config::schema::bars::HyprlandWorkspacesConfig;
use okshell_services::compositor::{CompositorEvent, Workspace, WorkspaceId};
use okshell_services::compositor_service;
use okshell_utils::hover_scroll::attach_hover_scroll;
use relm4::gtk::{Orientation, RevealerTransitionType};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk,
    gtk::prelude::*,
};
use tracing::error;

#[derive(Clone, Debug)]
pub enum WsRow {
    /// Before the first workspace of the output with this connector name.
    Divider(String),
    Workspace(Workspace),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WsRowKey {
    /// Before the first workspace of the output with this connector name.
    Divider(String),
    Workspace(WorkspaceId),
}

pub(crate) struct HyprlandWorkspacesModel {
    dynamic_box: Controller<DynamicBoxModel<WsRow, WsRowKey>>,
    orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum HyprlandWorkspacesInput {}

#[derive(Debug)]
pub(crate) enum HyprlandWorkspacesOutput {}

pub(crate) struct HyprlandWorkspacesInit {
    pub(crate) orientation: Orientation,
    pub(crate) config: HyprlandWorkspacesConfig,
}

#[derive(Debug)]
pub(crate) enum HyprlandWorkspacesCommandOutput {
    WorkspacesChanged,
    ActiveWorkspaceChanged,
}

#[relm4::component(pub)]
impl Component for HyprlandWorkspacesModel {
    type CommandOutput = HyprlandWorkspacesCommandOutput;
    type Input = HyprlandWorkspacesInput;
    type Output = HyprlandWorkspacesOutput;
    type Init = HyprlandWorkspacesInit;

    view! {
        #[root]
        #[name = "workspace_box"]
        gtk::Box {
            add_css_class: "hyprland-workspaces-bar-widget",
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_main_watcher(&sender);

        let divider_orientation = if params.orientation == Orientation::Horizontal {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };

        let factory = DynamicBoxFactory::<WsRow, WsRowKey> {
            id: Box::new(|item| match item {
                WsRow::Divider(output) => WsRowKey::Divider(output.clone()),
                WsRow::Workspace(workspace) => WsRowKey::Workspace(workspace.id.clone()),
            }),
            create: Box::new(move |item| match item {
                WsRow::Workspace(workspace) => {
                    let controller: Controller<HyprlandWorkspaceModel> =
                        HyprlandWorkspaceModel::builder()
                            .launch(HyprlandWorkspaceInit {
                                workspace: workspace.clone(),
                                config: params.config.clone(),
                            })
                            .detach();
                    Box::new(controller) as Box<dyn GenericWidgetController>
                }
                WsRow::Divider(_) => {
                    let sep = gtk::Separator::new(divider_orientation);
                    sep.add_css_class("workspace-divider");
                    Box::new(SimpleWidgetController::new(sep.upcast()))
                }
            }),
            update: None,
        };

        let transition_type = if params.orientation == Orientation::Horizontal {
            RevealerTransitionType::SwingLeft
        } else {
            RevealerTransitionType::SwingUp
        };

        let dynamic: Controller<DynamicBoxModel<WsRow, WsRowKey>> = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory,
                orientation: params.orientation,
                spacing: 0,
                transition_type,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: false,
            })
            .detach();

        let model = HyprlandWorkspacesModel {
            dynamic_box: dynamic,
            orientation: params.orientation,
        };

        let widgets = view_output!();

        widgets.workspace_box.append(model.dynamic_box.widget());

        let workspaces = Self::workspaces_with_dividers(compositor_service().workspaces());

        model
            .dynamic_box
            .sender()
            .send(DynamicBoxInput::SetItems(workspaces))
            .unwrap();

        let _handles = attach_hover_scroll(&widgets.workspace_box, move |_dx, dy, _hovered, _| {
            if dy < 0.0 {
                focus_previous_workspace()
            } else if dy > 0.0 {
                focus_next_workspace()
            }
        });

        ComponentParts { model, widgets }
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            HyprlandWorkspacesCommandOutput::WorkspacesChanged => {
                let workspaces = Self::workspaces_with_dividers(compositor_service().workspaces());

                self.dynamic_box
                    .sender()
                    .send(DynamicBoxInput::SetItems(workspaces))
                    .unwrap();
            }
            HyprlandWorkspacesCommandOutput::ActiveWorkspaceChanged => {
                let active_workspaces = compositor_service().active_workspaces();

                self.dynamic_box.model().for_each_entry(|_, entry| {
                    if let Some(ctrl) = entry
                        .controller
                        .as_ref()
                        .downcast_ref::<Controller<HyprlandWorkspaceModel>>()
                    {
                        let _ = ctrl.sender().send(HyprlandWorkspaceInput::ActiveUpdate(
                            active_workspaces.clone(),
                        ));
                    }
                })
            }
        }
    }
}

impl HyprlandWorkspacesModel {
    fn spawn_main_watcher(sender: &ComponentSender<Self>) {
        sender.command(move |out, shutdown| {
            async move {
                let compositor = compositor_service();
                let mut events = compositor.events();
                let shutdown_fut = shutdown.wait();
                tokio::pin!(shutdown_fut);

                loop {
                    tokio::select! {
                        () = &mut shutdown_fut => return,
                        event = events.next() => {
                            let Some(event) = event else { continue; };
                            match event {
                                CompositorEvent::ActiveWorkspaceChanged => {
                                    let _ = out.send(HyprlandWorkspacesCommandOutput::ActiveWorkspaceChanged);
                                }
                                CompositorEvent::WorkspacesChanged => {
                                    let _ = out.send(HyprlandWorkspacesCommandOutput::WorkspacesChanged);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        });
    }

    fn workspaces_with_dividers(mut workspaces: Vec<Workspace>) -> Vec<WsRow> {
        // Sort by output then id
        workspaces.sort_by_cached_key(|w| {
            let id = w.id.to_string();
            let number = id.parse::<i64>().ok();
            // Numeric ids first, in numeric order; named ones after, alphabetically.
            (w.output.clone(), number.is_none(), number, id)
        });

        let mut out = Vec::with_capacity(workspaces.len() + 4);
        let mut last_output: Option<String> = None;

        for workspace in workspaces {
            if workspace.special {
                continue;
            }
            if let Some(output) = workspace.output.clone() {
                if last_output.as_ref().is_some_and(|o| *o != output) {
                    out.push(WsRow::Divider(output.clone()));
                }

                out.push(WsRow::Workspace(workspace));
                last_output = Some(output);
            }
        }

        out
    }
}

fn focus_previous_workspace() {
    tokio::spawn(async {
        if let Err(e) = compositor_service().focus_previous_workspace().await {
            error!(error = %e, "Failed to switch workspace");
        }
    });
}

fn focus_next_workspace() {
    tokio::spawn(async {
        if let Err(e) = compositor_service().focus_next_workspace().await {
            error!(error = %e, "Failed to switch workspace");
        }
    });
}
