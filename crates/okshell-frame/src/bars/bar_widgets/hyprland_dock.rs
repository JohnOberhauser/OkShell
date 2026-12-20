use crate::bars::bar::BarType;
use crate::bars::bar_widgets::app_launcher::{
    AppLauncherInit, AppLauncherModel, AppLauncherOutput,
};
use crate::bars::bar_widgets::hyprland_dock::HyprlandDockOutput::AppLauncherClicked;
use crate::bars::bar_widgets::hyprland_dock_item::{
    HyprlandDockItemInit, HyprlandDockItemInput, HyprlandDockItemModel,
};
use futures::StreamExt;
use okshell_cache::pinned_apps::{
    PinnedApp, PinnedAppsStateStoreFields, pinned_apps_store, set_pinned_class,
};
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel, DynamicBoxOutput,
};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetControllerExtSafe;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::watch;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{IconsStoreFields, ThemeStoreFields};
use okshell_services::hyprland_service;
use okshell_utils::shell_apps;
use reactive_graph::traits::*;
use relm4::gtk::{Orientation, RevealerTransitionType};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk,
    gtk::prelude::*,
};
use std::sync::Arc;
use wayle_hyprland::{Address, Client, HyprlandEvent};

#[derive(Clone, Debug)]
pub struct DockItem {
    class: String,
    client_count: i16,
    pinned: bool,
}

pub(crate) struct HyprlandDockModel {
    dynamic_box: Controller<DynamicBoxModel<DockItem, String>>,
    orientation: Orientation,
    app_launcher_controller: Controller<AppLauncherModel>,
    ordered_keys: Vec<String>,
    /// Running class -> desktop id it resolves to (`None` if unresolved). Cached because
    /// resolving scans every installed app.
    class_desktop_ids: std::collections::HashMap<String, Option<String>>,
    _effect: EffectScope,
}

#[derive(Debug)]
pub(crate) enum HyprlandDockInput {
    ThemeChanged,
    OnReordered(Vec<String>),
}

#[derive(Debug)]
pub(crate) enum HyprlandDockOutput {
    AppLauncherClicked,
}

pub(crate) struct HyprlandDockInit {
    pub(crate) orientation: Orientation,
    pub(crate) bar_type: BarType,
}

#[derive(Debug)]
pub(crate) enum HyprlandDockCommandOutput {
    ClientsChanged(Vec<Arc<Client>>),
    ActiveWindowChanged(Address),
}

#[relm4::component(pub)]
impl Component for HyprlandDockModel {
    type CommandOutput = HyprlandDockCommandOutput;
    type Input = HyprlandDockInput;
    type Output = HyprlandDockOutput;
    type Init = HyprlandDockInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "hyprland-dock-bar-widget",
            set_orientation: model.orientation,
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            set_spacing: 2,

            model.dynamic_box.widget().clone() {},

            model.app_launcher_controller.widget().clone() {},
        },
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_main_watcher(&sender);
        Self::spawn_active_window_watcher(&sender);

        let factory = DynamicBoxFactory::<DockItem, String> {
            id: Box::new(|item| item.class.clone()),
            create: Box::new(move |item| {
                let controller: Controller<HyprlandDockItemModel> =
                    HyprlandDockItemModel::builder()
                        .launch(HyprlandDockItemInit {
                            class: item.class.clone(),
                            client_count: item.client_count,
                            bar_type: params.bar_type,
                            orientation: params.orientation,
                            pinned: item.pinned,
                        })
                        .detach();
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            update: None,
        };

        let transition_type = if params.orientation == Orientation::Horizontal {
            RevealerTransitionType::SwingLeft
        } else {
            RevealerTransitionType::SwingUp
        };

        let dynamic: Controller<DynamicBoxModel<DockItem, String>> = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory,
                orientation: params.orientation,
                spacing: 2,
                transition_type,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: true,
            })
            .forward(sender.input_sender(), |msg| match msg {
                DynamicBoxOutput::Reordered(keys) => HyprlandDockInput::OnReordered(keys),
            });

        let app_launcher_controller = AppLauncherModel::builder()
            .launch(AppLauncherInit {
                orientation: params.orientation,
            })
            .forward(sender.output_sender(), |msg| match msg {
                AppLauncherOutput::Clicked => AppLauncherClicked,
            });

        let mut effects = EffectScope::new();

        let pinned_apps_store = pinned_apps_store();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let store = pinned_apps_store.clone();
            let _ = store.apps().get();
            let hyprland = hyprland_service();
            let clients = hyprland.clients.get();
            let _ = sender_clone
                .command_sender()
                .send(HyprlandDockCommandOutput::ClientsChanged(clients));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .app_icon_theme()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .apply_theme_filter()
                .get();
            let _ = config_manager().config().theme().theme().get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .filter_strength()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .monochrome_strength()
                .get();
            let _ = config_manager()
                .config()
                .theme()
                .icons()
                .contrast_strength()
                .get();
            sender_clone.input(HyprlandDockInput::ThemeChanged);
        });

        let model = HyprlandDockModel {
            dynamic_box: dynamic,
            orientation: params.orientation,
            app_launcher_controller,
            ordered_keys: Vec::new(),
            class_desktop_ids: std::collections::HashMap::new(),
            _effect: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            HyprlandDockInput::ThemeChanged => {
                let theme = config_manager()
                    .config()
                    .theme()
                    .icons()
                    .app_icon_theme()
                    .get_untracked();
                let apply_theme = config_manager()
                    .config()
                    .theme()
                    .icons()
                    .apply_theme_filter()
                    .get_untracked();
                let color_theme = config_manager().config().theme().theme().get_untracked();
                let filter_strength = config_manager()
                    .config()
                    .theme()
                    .icons()
                    .filter_strength()
                    .get_untracked()
                    .get();
                let monochrome_strength = config_manager()
                    .config()
                    .theme()
                    .icons()
                    .monochrome_strength()
                    .get_untracked()
                    .get();
                let contrast_strength = config_manager()
                    .config()
                    .theme()
                    .icons()
                    .contrast_strength()
                    .get_untracked()
                    .get();

                self.dynamic_box.model().for_each_entry(|_, entry| {
                    if let Some(ctrl) = entry
                        .controller
                        .as_ref()
                        .downcast_ref::<Controller<HyprlandDockItemModel>>()
                    {
                        let sender = ctrl.sender().clone();
                        let theme = theme.clone();
                        let color_theme = color_theme;

                        let _ = sender.send(HyprlandDockItemInput::ThemeChanged(
                            theme,
                            color_theme,
                            apply_theme,
                            filter_strength,
                            monochrome_strength,
                            contrast_strength,
                        ));
                    }
                });
            }
            HyprlandDockInput::OnReordered(classes_in_new_order) => {
                self.ordered_keys = classes_in_new_order.clone();

                let store = pinned_apps_store();
                let current_pinned = store.read_untracked().apps.clone();

                let pinned_map: std::collections::HashMap<&str, _> = current_pinned
                    .iter()
                    .map(|app| (app.hyprland_class.as_str(), app))
                    .collect();

                let reordered_pinned: Vec<_> = classes_in_new_order
                    .iter()
                    .filter_map(|class| pinned_map.get(class.as_str()).copied().cloned())
                    .collect();

                if reordered_pinned
                    .iter()
                    .map(|a| &a.hyprland_class)
                    .collect::<Vec<_>>()
                    != current_pinned
                        .iter()
                        .map(|a| &a.hyprland_class)
                        .collect::<Vec<_>>()
                {
                    store.write().apps = reordered_pinned;
                }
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
            HyprlandDockCommandOutput::ClientsChanged(clients) => {
                let mut sorted_clients = clients.to_vec();
                sorted_clients.sort_by_key(|c| c.pid.get());

                let mut counts: std::collections::HashMap<String, i16> =
                    std::collections::HashMap::new();
                for client in &sorted_clients {
                    *counts.entry(client.class.get().to_string()).or_insert(0) += 1;
                }

                let pinned_apps = self.correct_pinned_classes(&sorted_clients, &counts);

                // Build pinned rows first (may have 0 running clients).
                let mut seen = std::collections::HashSet::new();
                let mut rows: Vec<DockItem> = pinned_apps
                    .iter()
                    .map(|app| {
                        seen.insert(app.hyprland_class.clone());
                        DockItem {
                            class: app.hyprland_class.clone(),
                            client_count: *counts.get(&app.hyprland_class).unwrap_or(&0),
                            pinned: true,
                        }
                    })
                    .collect();

                // Then append running apps that aren't pinned.
                let unpinned_rows = sorted_clients
                    .iter()
                    .map(|client| client.class.get().to_string())
                    .filter(|class| seen.insert(class.clone()))
                    .map(|class| DockItem {
                        client_count: *counts.get(&class).unwrap_or(&0),
                        class,
                        pinned: false,
                    });
                rows.extend(unpinned_rows);

                // Sort rows according to remembered drag-and-drop order.
                if !self.ordered_keys.is_empty() {
                    let position_map: std::collections::HashMap<&str, usize> = self
                        .ordered_keys
                        .iter()
                        .enumerate()
                        .map(|(i, k)| (k.as_str(), i))
                        .collect();

                    rows.sort_by_key(|item| {
                        position_map
                            .get(item.class.as_str())
                            .copied()
                            .unwrap_or(usize::MAX)
                    });
                }

                // Prune ordered_keys: remove classes that no longer exist in the dock.
                let current_classes: std::collections::HashSet<&str> =
                    rows.iter().map(|r| r.class.as_str()).collect();
                self.ordered_keys
                    .retain(|k| current_classes.contains(k.as_str()));

                self.dynamic_box
                    .sender()
                    .send(DynamicBoxInput::SetItems(rows))
                    .unwrap();

                // Update each entry's client count and pinned state.
                let pinned_classes: std::collections::HashSet<&str> = pinned_apps
                    .iter()
                    .map(|a| a.hyprland_class.as_str())
                    .collect();

                self.dynamic_box.model().for_each_entry(|_, entry| {
                    if let Some(ctrl) = entry
                        .controller
                        .as_ref()
                        .downcast_ref::<Controller<HyprlandDockItemModel>>()
                    {
                        let model = ctrl.model();
                        let count = *counts.get(&model.class).unwrap_or(&0);
                        if model.client_count != count {
                            let _ = ctrl
                                .sender()
                                .send(HyprlandDockItemInput::ClientCountChanged(count));
                        }
                        let is_pinned = pinned_classes.contains(model.class.as_str());
                        if model.pinned != is_pinned {
                            let _ = ctrl
                                .sender()
                                .send(HyprlandDockItemInput::PinnedChanged(is_pinned));
                        }
                    }
                });
            }
            HyprlandDockCommandOutput::ActiveWindowChanged(address) => {
                let hyprland = hyprland_service();
                let clients = hyprland.clients.get();
                self.dynamic_box.model().for_each_entry(|_, entry| {
                    if let Some(ctrl) = entry
                        .controller
                        .as_ref()
                        .downcast_ref::<Controller<HyprlandDockItemModel>>()
                    {
                        let model = ctrl.model();
                        let is_selected = clients
                            .iter()
                            .filter(|client| client.class.get() == model.class)
                            .any(|client| client.address.get() == address);
                        if is_selected {
                            let _ = ctrl
                                .sender()
                                .send(HyprlandDockItemInput::Selected(address.clone()));
                        } else {
                            let _ = ctrl.sender().send(HyprlandDockItemInput::Unselected);
                        }
                    }
                });
            }
        }
    }
}

impl HyprlandDockModel {
    fn spawn_main_watcher(sender: &ComponentSender<Self>) {
        let hyprland = hyprland_service();
        let clients = hyprland.clients.clone();

        watch!(sender, [clients.watch()], |out| {
            let _ = out.send(HyprlandDockCommandOutput::ClientsChanged(clients.get()));
        })
    }

    fn spawn_active_window_watcher(sender: &ComponentSender<Self>) {
        sender.command(move |out, shutdown| {
            async move {
                let hyprland = hyprland_service();
                let mut events = hyprland.events();
                let shutdown_fut = shutdown.wait();
                tokio::pin!(shutdown_fut);

                loop {
                    tokio::select! {
                        () = &mut shutdown_fut => return,
                        event = events.next() => {
                            let Some(event) = event else { continue; };
                            if let HyprlandEvent::ActiveWindowV2 { address } = event {
                                let _ = out.send(HyprlandDockCommandOutput::ActiveWindowChanged(address));
                            }
                        }
                    }
                }
            }
        });
    }
}

impl HyprlandDockModel {
    /// Pins made from the app launcher store a guessed class. When a running window's class
    /// resolves to a pinned app whose stored class has no running windows, the guess was wrong:
    /// store the real class so the pin and the window share one dock item. Returns the
    /// (possibly corrected) pinned apps.
    fn correct_pinned_classes(
        &mut self,
        sorted_clients: &[Arc<Client>],
        counts: &std::collections::HashMap<String, i16>,
    ) -> Vec<PinnedApp> {
        // Forget classes that are gone so a relaunched app is resolved afresh
        // (e.g. after its .desktop file was installed).
        self.class_desktop_ids
            .retain(|class, _| counts.contains_key(class));

        let store = pinned_apps_store();
        let pinned_apps = store.read_untracked().apps.clone();

        let mut stale: Vec<&PinnedApp> = pinned_apps
            .iter()
            .filter(|app| !counts.contains_key(&app.hyprland_class))
            .collect();
        if stale.is_empty() {
            return pinned_apps;
        }

        let pinned_classes: std::collections::HashSet<&str> = pinned_apps
            .iter()
            .map(|a| a.hyprland_class.as_str())
            .collect();

        let mut corrections: Vec<(String, String, String)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for client in sorted_clients {
            let class = client.class.get().to_string();
            if pinned_classes.contains(class.as_str()) || !seen.insert(class.clone()) {
                continue;
            }
            let desktop_id = self
                .class_desktop_ids
                .entry(class.clone())
                .or_insert_with(|| {
                    shell_apps::app_info_for_class(&class)
                        .and_then(|info| shell_apps::launcher_id(&info))
                        .map(|id| id.to_string())
                })
                .clone();
            let Some(desktop_id) = desktop_id else {
                continue;
            };
            if let Some(pos) = stale.iter().position(|app| app.desktop_id == desktop_id) {
                let app = stale.remove(pos);
                corrections.push((desktop_id, app.hyprland_class.clone(), class));
            }
            if stale.is_empty() {
                break;
            }
        }

        if corrections.is_empty() {
            return pinned_apps;
        }

        for (desktop_id, old_class, new_class) in &corrections {
            // Keep the pinned item's drag-and-drop position under its new class.
            if self.ordered_keys.contains(old_class) {
                self.ordered_keys.retain(|k| k != new_class);
                for key in self.ordered_keys.iter_mut().filter(|k| *k == old_class) {
                    *key = new_class.clone();
                }
            }
            set_pinned_class(desktop_id, new_class);
        }

        store.read_untracked().apps.clone()
    }
}
