use crate::bars::bar_widgets::workspace::{WorkspaceInit, WorkspaceInput, WorkspaceModel};
use futures::StreamExt;
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_common::dynamic_box::simple_widget_controller::SimpleWidgetController;
use okshell_config::schema::bars::WorkspacesConfig;
use okshell_services::compositor::{CompositorEvent, Workspace, WorkspaceId};
use okshell_services::compositor_service;
use okshell_utils::hover_scroll::attach_hover_scroll;
use relm4::gtk::{Orientation, RevealerTransitionType, gdk};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk,
    gtk::prelude::*,
};
use std::collections::HashSet;
use std::hash::Hash;
use std::time::Duration;
use tokio::time::{Instant, sleep_until};
use tracing::error;

/// How long to collect workspace changes before showing them. Leaving an empty workspace
/// for a new one is reported as separate changes, which should animate together. A switch
/// to another workspace is shown at once, along with any changes collected by then.
const CHANGE_BATCH_WINDOW: Duration = Duration::from_millis(50);

#[derive(Clone, Debug)]
pub enum WsRow {
    /// Before the first workspace of the output with this connector name.
    Divider(String),
    Workspace {
        slot: SlotKey,
        workspace: Workspace,
        is_active: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum WsRowKey {
    /// Before the first workspace of the output with this connector name.
    Divider(String),
    Workspace(SlotKey),
}

pub(crate) struct WorkspacesModel {
    dynamic_box: Controller<DynamicBoxModel<WsRow, WsRowKey>>,
    orientation: Orientation,
    /// Connector name of the only output to show workspaces of. `None` shows them all.
    only_output: Option<String>,
    /// The buttons being shown, in order.
    slots: Vec<Slot>,
    /// The workspaces that were being shown on an output at the last refresh.
    active: HashSet<WorkspaceId>,
    /// Workspaces that were switched away from and are still open.
    left: HashSet<WorkspaceId>,
}

#[derive(Debug)]
pub(crate) enum WorkspacesInput {}

#[derive(Debug)]
pub(crate) enum WorkspacesOutput {}

pub(crate) struct WorkspacesInit {
    pub(crate) orientation: Orientation,
    pub(crate) monitor: gdk::Monitor,
    pub(crate) config: WorkspacesConfig,
}

#[derive(Debug)]
pub(crate) enum WorkspacesCommandOutput {
    Changed,
}

#[relm4::component(pub)]
impl Component for WorkspacesModel {
    type CommandOutput = WorkspacesCommandOutput;
    type Input = WorkspacesInput;
    type Output = WorkspacesOutput;
    type Init = WorkspacesInit;

    view! {
        #[root]
        #[name = "workspace_box"]
        gtk::Box {
            add_css_class: "workspaces-bar-widget",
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

        let only_output = if params.config.all_monitors {
            None
        } else {
            params.monitor.connector().map(|c| c.to_string())
        };

        let factory = DynamicBoxFactory::<WsRow, WsRowKey> {
            id: Box::new(|item| match item {
                WsRow::Divider(output) => WsRowKey::Divider(output.clone()),
                WsRow::Workspace { slot, .. } => WsRowKey::Workspace(slot.clone()),
            }),
            create: Box::new(move |item| match item {
                WsRow::Workspace {
                    workspace,
                    is_active,
                    ..
                } => {
                    let controller: Controller<WorkspaceModel> = WorkspaceModel::builder()
                        .launch(WorkspaceInit {
                            workspace: workspace.clone(),
                            is_active: *is_active,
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
            // Besides switching, labels can change, such as when a workspace before this
            // one closes, and a slot can be taken over by another workspace.
            update: Some(Box::new(|controller, item| {
                if let WsRow::Workspace {
                    workspace,
                    is_active,
                    ..
                } = item
                    && let Some(controller) = controller
                        .as_ref()
                        .downcast_ref::<Controller<WorkspaceModel>>()
                {
                    controller.emit(WorkspaceInput::Update {
                        workspace: workspace.clone(),
                        is_active: *is_active,
                    });
                }
            })),
        };

        // Slide rather than swing: a swing's size isn't linear, so one workspace replacing
        // another would briefly take up the space of 1.4 and make the bar bulge.
        let transition_type = if params.orientation == Orientation::Horizontal {
            RevealerTransitionType::SlideLeft
        } else {
            RevealerTransitionType::SlideUp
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

        let mut model = WorkspacesModel {
            dynamic_box: dynamic,
            orientation: params.orientation,
            only_output,
            slots: Vec::new(),
            active: HashSet::new(),
            left: HashSet::new(),
        };

        let widgets = view_output!();

        widgets.workspace_box.append(model.dynamic_box.widget());

        model.refresh();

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
            WorkspacesCommandOutput::Changed => self.refresh(),
        }
    }
}

impl WorkspacesModel {
    fn spawn_main_watcher(sender: &ComponentSender<Self>) {
        sender.command(move |out, shutdown| async move {
            let compositor = compositor_service();
            let mut events = compositor.events();
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);

            // When to report the changes collected so far. Later changes don't push it back.
            let mut report_at: Option<Instant> = None;

            loop {
                tokio::select! {
                    () = &mut shutdown_fut => return,
                    () = sleep_until(report_at.unwrap_or_else(Instant::now)), if report_at.is_some() => {
                        report_at = None;
                        let _ = out.send(WorkspacesCommandOutput::Changed);
                    }
                    event = events.next() => {
                        let Some(event) = event else { continue; };
                        match event {
                            CompositorEvent::ActiveWorkspaceChanged => {
                                report_at = None;
                                let _ = out.send(WorkspacesCommandOutput::Changed);
                            }
                            CompositorEvent::WorkspacesChanged => {
                                report_at.get_or_insert_with(|| Instant::now() + CHANGE_BATCH_WINDOW);
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
    }

    /// Shows the compositor's current workspaces.
    fn refresh(&mut self) {
        let compositor = compositor_service();
        let active: HashSet<WorkspaceId> = compositor.active_workspaces().into_iter().collect();
        let mut workspaces = compositor.workspaces();

        self.left.extend(self.active.difference(&active).cloned());
        self.left
            .retain(|id| !active.contains(id) && workspaces.iter().any(|w| w.id == *id));
        self.active = active;

        // One that was just left and is about to close goes now rather than when the
        // compositor gets to it, so that it leaves together with the new one arriving.
        workspaces.retain(|w| {
            !w.special
                && w.output.is_some()
                && (self.only_output.is_none() || w.output == self.only_output)
                && !(w.closes_when_left && self.left.contains(&w.id))
        });
        workspaces.sort_by(Workspace::display_order);

        let open: Vec<_> = workspaces
            .iter()
            .map(|w| (w.id.clone(), w.output.clone()))
            .collect();
        self.slots = assign_slots(&self.slots, &open);
        let rows = rows_with_dividers(workspaces, &self.slots, &self.active);
        self.dynamic_box.emit(DynamicBoxInput::SetItems(rows));
    }
}

/// A button's place in the bar, and the workspace it stands for.
#[derive(Clone, Debug, PartialEq)]
struct Slot<Id = WorkspaceId> {
    key: SlotKey<Id>,
    workspace: Id,
    output: Option<String>,
}

/// The workspace the slot was made for, and a number in case that workspace is open
/// again while the slot stands for another one.
type SlotKey<Id = WorkspaceId> = (Id, u32);

/// Gives each workspace a slot. Workspaces keep the one they have, and one that takes the
/// place of another takes over its slot, so the button stays put and only its label changes.
///
/// `workspaces` are the ids and outputs of the open ones, in order.
fn assign_slots<Id: Clone + Eq + Hash>(
    old: &[Slot<Id>],
    workspaces: &[(Id, Option<String>)],
) -> Vec<Slot<Id>> {
    let is_open = |id: &Id| workspaces.iter().any(|(open, _)| open == id);

    // Slots of closed workspaces, with the still open workspace before each.
    let mut vacant: Vec<(Option<&Id>, &Slot<Id>)> = Vec::new();
    let mut before = None;
    for slot in old {
        if is_open(&slot.workspace) {
            before = Some(&slot.workspace);
        } else {
            vacant.push((before, slot));
        }
    }

    let mut used: HashSet<SlotKey<Id>> = old.iter().map(|s| s.key.clone()).collect();
    let mut before = None;
    workspaces
        .iter()
        .map(|(id, output)| {
            let key = if let Some(slot) = old.iter().find(|s| s.workspace == *id) {
                before = Some(id);
                Some(slot.key.clone())
            } else {
                vacant
                    .iter()
                    .position(|(b, slot)| *b == before && slot.output == *output)
                    .map(|i| vacant.remove(i).1.key.clone())
            };
            let key = key.unwrap_or_else(|| {
                (0..)
                    .map(|n| (id.clone(), n))
                    .find(|key| !used.contains(key))
                    .expect("there are more numbers than slots")
            });
            used.insert(key.clone());
            Slot {
                key,
                workspace: id.clone(),
                output: output.clone(),
            }
        })
        .collect()
}

/// `slots` are those of `workspaces`, in the same order.
fn rows_with_dividers(
    workspaces: Vec<Workspace>,
    slots: &[Slot],
    active: &HashSet<WorkspaceId>,
) -> Vec<WsRow> {
    let mut out = Vec::with_capacity(workspaces.len() + 4);
    let mut last_output: Option<String> = None;

    for (workspace, slot) in workspaces.into_iter().zip(slots) {
        if let Some(output) = &workspace.output
            && last_output.as_ref() != Some(output)
        {
            if last_output.is_some() {
                out.push(WsRow::Divider(output.clone()));
            }
            last_output = Some(output.clone());
        }
        out.push(WsRow::Workspace {
            slot: slot.key.clone(),
            is_active: active.contains(&workspace.id),
            workspace,
        });
    }

    out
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

#[cfg(test)]
mod tests {
    use super::*;

    fn update(old: &[Slot<u32>], workspaces: &[(u32, &str)]) -> Vec<Slot<u32>> {
        let workspaces: Vec<_> = workspaces
            .iter()
            .map(|(id, output)| (*id, Some(output.to_string())))
            .collect();
        assign_slots(old, &workspaces)
    }

    fn keys(slots: &[Slot<u32>]) -> Vec<SlotKey<u32>> {
        slots.iter().map(|s| s.key).collect()
    }

    #[test]
    fn a_replacement_takes_over_the_slot() {
        let old = update(&[], &[(1, "A"), (2, "A"), (3, "A")]);
        let new = update(&old, &[(1, "A"), (2, "A"), (4, "A")]);
        assert_eq!(keys(&new), keys(&old));
        assert_eq!(new[2].workspace, 4);
    }

    #[test]
    fn a_new_workspace_elsewhere_gets_its_own_slot() {
        // 3 was before 5, and 6 comes after it.
        let old = update(&[], &[(1, "A"), (3, "A"), (5, "A")]);
        let new = update(&old, &[(1, "A"), (5, "A"), (6, "A")]);
        assert_eq!(keys(&new), [(1, 0), (5, 0), (6, 0)]);
    }

    #[test]
    fn slots_are_not_taken_over_from_another_output() {
        let old = update(&[], &[(1, "A"), (2, "A")]);
        let new = update(&old, &[(1, "A"), (3, "B")]);
        assert_eq!(keys(&new), [(1, 0), (3, 0)]);
    }

    #[test]
    fn keys_stay_unique_when_a_workspace_returns() {
        let first = update(&[], &[(3, "A")]);
        let swapped = update(&first, &[(4, "A")]);
        let both = update(&swapped, &[(3, "A"), (4, "A")]);
        assert_eq!(keys(&both), [(3, 1), (3, 0)]);
    }
}
