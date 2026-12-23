use crate::bars::bar::BarType;
use crate::common_widgets::window_focus;
use gio_unix::DesktopAppInfo;
use okshell_cache::pinned_apps::{PinnedApp, pin_app, unpin_class};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{IconsStoreFields, ThemeStoreFields, Themes};
use okshell_i18n::t;
use okshell_services::compositor::{Window, WindowId, Workspace};
use okshell_services::compositor_service;
use okshell_utils::app_icon::app_icon::set_icon;
use okshell_utils::shell_apps;
use okshell_utils::strings::truncate_string;
use reactive_graph::traits::GetUntracked;
use relm4::gtk::glib::{self, variant::ToVariant};
use relm4::gtk::prelude::{
    ActionMapExt, AppInfoExt, ButtonExt, OrientableExt, PopoverExt, WidgetExt,
};
use relm4::gtk::{Orientation, gio};
use relm4::{Component, ComponentParts, ComponentSender, Sender, WidgetTemplate, gtk};
use tracing::error;

const MAX_MENU_ITEM_LENGTH: usize = 25;

#[derive(Debug, Clone)]
pub(crate) struct DockItemModel {
    pub(crate) class: String,
    app_info: Option<DesktopAppInfo>,
    pub(crate) client_count: i16,
    bar_type: BarType,
    orientation: Orientation,
    pub(crate) is_selected: bool,
    last_selected_window: Option<WindowId>,
    popover: Option<gtk::PopoverMenu>,
    /// Desktop id this item is pinned with; `None` if not pinned.
    pub(crate) pinned_desktop_id: Option<String>,
}

#[derive(Debug)]
pub(crate) enum DockItemInput {
    LeftClicked,
    RightClicked,
    ThemeChanged(String, Themes, bool, f64, f64, f64),
    ClientCountChanged(i16),
    Selected(WindowId),
    Unselected,
    /// The desktop id the item is now pinned with, or `None` if unpinned.
    PinnedChanged(Option<String>),
}

#[derive(Debug)]
pub(crate) enum DockItemOutput {}

pub(crate) struct DockItemInit {
    pub(crate) class: String,
    pub(crate) client_count: i16,
    pub(crate) bar_type: BarType,
    pub(crate) orientation: Orientation,
    pub(crate) pinned_desktop_id: Option<String>,
}

#[derive(Debug)]
pub(crate) enum DockItemCommandOutput {}

#[relm4::widget_template(pub)]
impl WidgetTemplate for IndicatorDot {
    view! {
        gtk::Box {
            set_can_target: false,
            set_can_focus: false,
            set_hexpand: false,
            set_vexpand: false,
        }
    }
}

#[relm4::widget_template(pub)]
impl WidgetTemplate for IndicatorLine {
    view! {
        gtk::Box {
            set_can_target: false,
            set_can_focus: false,
            set_hexpand: false,
            set_vexpand: false,
        }
    }
}

#[relm4::component(pub)]
impl Component for DockItemModel {
    type CommandOutput = DockItemCommandOutput;
    type Input = DockItemInput;
    type Output = DockItemOutput;
    type Init = DockItemInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "dock-item",

            gtk::Overlay {
                add_overlay = &gtk::Box {
                    add_css_class: "bar-dock-indicator-container",
                    set_orientation: model.orientation,
                    set_can_target: false,
                    set_can_focus: false,
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: match model.bar_type {
                        BarType::Top => {
                            gtk::Align::Center
                        }
                        BarType::Bottom => {
                            gtk::Align::Center
                        }
                        BarType::Left => {
                            gtk::Align::Start
                        }
                        BarType::Right => {
                            gtk::Align::End
                        }
                    },
                    set_valign: match model.bar_type {
                        BarType::Top => {
                            gtk::Align::Start
                        }
                        BarType::Bottom => {
                            gtk::Align::End
                        }
                        BarType::Left => {
                            gtk::Align::Center
                        }
                        BarType::Right => {
                            gtk::Align::Center
                        }
                    },

                    #[template]
                    IndicatorDot {
                        #[watch]
                        set_css_classes: if model.is_selected {
                            &["bar-dock-indicator", "selected"]
                        } else {
                            &["bar-dock-indicator"]
                        },
                        #[watch]
                        set_visible: model.client_count > 0 && model.client_count <= 3,
                    },

                    #[template]
                    IndicatorDot {
                        #[watch]
                        set_css_classes: if model.is_selected {
                            &["bar-dock-indicator", "selected"]
                        } else {
                            &["bar-dock-indicator"]
                        },
                        #[watch]
                        set_visible: model.client_count > 1 && model.client_count <= 3,
                    },

                    #[template]
                    IndicatorDot {
                        #[watch]
                        set_css_classes: if model.is_selected {
                            &["bar-dock-indicator", "selected"]
                        } else {
                            &["bar-dock-indicator"]
                        },
                        #[watch]
                        set_visible: model.client_count > 2 && model.client_count <= 3,
                    },

                    #[template]
                    IndicatorLine {
                        #[watch]
                        set_css_classes: if model.orientation == Orientation::Horizontal {
                            if model.is_selected {
                                &["bar-dock-indicator-line-horizontal", "selected"]
                            } else {
                                &["bar-dock-indicator-line-horizontal"]
                            }
                        } else {
                            if model.is_selected {
                                &["bar-dock-indicator-line-vertical", "selected"]
                            } else {
                                &["bar-dock-indicator-line-vertical"]
                            }
                        },
                        #[watch]
                        set_visible: model.client_count > 3,
                    },
                },

                #[name = "button"]
                gtk::Button {
                    #[watch]
                    set_css_classes: if model.is_selected {
                        &["ok-button-primary-container", "ok-bar-widget"]
                    } else {
                        &["ok-button-surface", "ok-bar-widget"]
                    },
                    set_hexpand: false,
                    set_vexpand: false,
                    connect_clicked[sender] => move |_| {
                        sender.input(DockItemInput::LeftClicked);
                    },
                    add_controller = gtk::GestureClick::builder().button(3).build() {
                        connect_released[sender] => move |_, _, _, _| {
                            sender.input(DockItemInput::RightClicked);
                        },
                    },

                    #[name="image"]
                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let class = params.class;
        let client_count = params.client_count;

        let app_info = resolve_app_info(&class, params.pinned_desktop_id.as_deref());

        let model = DockItemModel {
            class,
            app_info,
            client_count,
            bar_type: params.bar_type,
            orientation: params.orientation,
            is_selected: false,
            last_selected_window: None,
            popover: None,
            pinned_desktop_id: params.pinned_desktop_id,
        };

        let widgets = view_output!();

        model.apply_icon(&widgets.image);

        model.check_selected(&sender);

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
            DockItemInput::LeftClicked => {
                let mut matching = windows_of(&self.class);
                matching.sort_by(|a, b| a.id.cmp(&b.id));

                // Launch the app if it's not already running
                if matching.is_empty() {
                    if let Some(app) = &self.app_info {
                        shell_apps::launch(app);
                    }
                    return;
                }

                // If the app is already focused, select the next window if there is one
                if self.is_selected
                    && let Some(last_selected_window) = &self.last_selected_window
                {
                    let current_idx = matching.iter().position(|w| w.id == *last_selected_window);
                    if let Some(idx) = current_idx {
                        let next_idx = (idx + 1) % matching.len();
                        focus_window(matching[next_idx].id.clone());
                        return;
                    }
                }

                // Select the app.  Try to select a window on this workspace, otherwise any window.
                window_focus::focus_app(&self.class);
            }
            DockItemInput::RightClicked => {
                let matching = windows_of(&self.class);

                let action_group = gio::SimpleActionGroup::new();
                let menu = gio::Menu::new();

                let menu_title: Option<String> = self
                    .app_info
                    .as_ref()
                    .map(|app| truncate_string(&app.name(), MAX_MENU_ITEM_LENGTH));

                if matching.is_empty() {
                    let mut general_section_title = None;

                    if let Some(app) = &self.app_info {
                        let actions = app.list_actions();
                        if actions.is_empty() {
                            general_section_title = menu_title.clone();
                        } else {
                            let app_actions_section = gio::Menu::new();
                            add_app_actions_to_menu(&app_actions_section, &action_group, app);
                            menu.append_section(menu_title.as_deref(), &app_actions_section);
                        }
                    }

                    let general_section = gio::Menu::new();
                    if let Some(app) = &self.app_info {
                        add_launch_to_menu(&general_section, &action_group, app);
                        if self.pinned_desktop_id.is_some() {
                            self.add_unpin_to_menu(&general_section, &action_group);
                        }
                    }
                    menu.append_section(general_section_title.as_deref(), &general_section);
                } else {
                    let details_section = gio::Menu::new();
                    add_window_details_to_menu(&details_section, &action_group, &self.class);
                    menu.append_section(menu_title.as_deref(), &details_section);

                    if let Some(last_selected_window) = &self.last_selected_window {
                        let focused_window =
                            matching.iter().find(|w| w.id == *last_selected_window);
                        if let Some(focused) = focused_window {
                            let focused_section = gio::Menu::new();
                            add_move_focused_window_to_menu(
                                &focused_section,
                                &action_group,
                                focused,
                            );
                            add_close_focused_to_menu(&focused_section, &action_group, focused);
                            menu.append_section(None, &focused_section);
                        }
                    }

                    if let Some(app) = &self.app_info {
                        let app_actions_section = gio::Menu::new();
                        add_app_actions_to_menu(&app_actions_section, &action_group, app);
                        menu.append_section(None, &app_actions_section);
                    }

                    let general_section = gio::Menu::new();
                    if let Some(app) = &self.app_info {
                        add_launch_to_menu(&general_section, &action_group, app);

                        if self.pinned_desktop_id.is_some() {
                            self.add_unpin_to_menu(&general_section, &action_group);
                        } else {
                            self.add_pin_to_menu(&general_section, &action_group, app);
                        }
                    }

                    add_quit_to_menu(&general_section, &action_group, &self.class);
                    menu.append_section(None, &general_section);
                }

                let popover = gtk::PopoverMenu::from_model(Some(&menu));
                popover.set_has_arrow(false);
                popover.insert_action_group("main", Some(&action_group));
                popover.set_parent(&widgets.root);

                popover.popup();

                self.popover = Some(popover);
            }
            DockItemInput::ThemeChanged(
                theme,
                color_theme,
                apply_theme,
                filter_strength,
                monochrome_strength,
                contrast_strength,
            ) => {
                let class = self.class.clone();
                set_icon(
                    &self.app_info,
                    &Some(class),
                    &widgets.image,
                    theme,
                    &color_theme,
                    apply_theme,
                    filter_strength,
                    monochrome_strength,
                    contrast_strength,
                );
            }
            DockItemInput::ClientCountChanged(count) => {
                self.client_count = count;
            }
            DockItemInput::Selected(window) => {
                self.is_selected = true;
                self.last_selected_window = Some(window);
            }
            DockItemInput::Unselected => {
                self.is_selected = false;
                self.last_selected_window = None;
            }
            DockItemInput::PinnedChanged(pinned_desktop_id) => {
                // Follow the pinned desktop file, e.g. when the item was created for a running
                // window before being pinned from the launcher under a different entry.
                if let Some(id) = &pinned_desktop_id
                    && self
                        .app_info
                        .as_ref()
                        .and_then(shell_apps::launcher_id)
                        .as_deref()
                        != Some(id.as_str())
                    && let Some(app_info) = load_desktop_id(id)
                {
                    self.app_info = Some(app_info);
                    self.apply_icon(&widgets.image);
                }
                self.pinned_desktop_id = pinned_desktop_id;
            }
        }

        self.update_view(widgets, sender);
    }

    fn shutdown(&mut self, _widgets: &mut Self::Widgets, _output: Sender<Self::Output>) {
        if let Some(popover) = self.popover.take() {
            popover.unparent();
        }
    }
}

impl DockItemModel {
    fn apply_icon(&self, image: &gtk::Image) {
        let icons = config_manager().config().theme().icons();
        set_icon(
            &self.app_info,
            &Some(self.class.clone()),
            image,
            icons.clone().app_icon_theme().get_untracked(),
            &config_manager().config().theme().theme().get_untracked(),
            icons.clone().apply_theme_filter().get_untracked(),
            icons.clone().filter_strength().get_untracked().get(),
            icons.clone().monochrome_strength().get_untracked().get(),
            icons.contrast_strength().get_untracked().get(),
        );
    }

    fn check_selected(&self, sender: &ComponentSender<Self>) {
        let class = self.class.clone();
        let sender = sender.clone();
        tokio::spawn(async move {
            let compositor = compositor_service();
            if let Some(focused) = compositor.focused_window().await
                && windows_of(&class).iter().any(|w| w.id == focused)
            {
                sender.input(DockItemInput::Selected(focused));
            }
        });
    }

    fn add_pin_to_menu(
        &self,
        menu: &gio::Menu,
        action_group: &gio::SimpleActionGroup,
        app: &DesktopAppInfo,
    ) {
        // Without a desktop id the pin couldn't be restored after a restart.
        let Some(desktop_id) = shell_apps::launcher_id(app).map(|id| id.to_string()) else {
            return;
        };
        let action = gio::SimpleAction::new("pin", None);
        let class = self.class.clone();
        action.connect_activate(move |_, _| {
            pin_app(PinnedApp {
                desktop_id: desktop_id.clone(),
                window_class: class.clone(),
            });
        });
        action_group.add_action(&action);
        menu.append(Some(&t!("dock-pin")), Some("main.pin"));
    }

    fn add_unpin_to_menu(&self, menu: &gio::Menu, action_group: &gio::SimpleActionGroup) {
        let action = gio::SimpleAction::new("unpin", None);
        let class = self.class.clone();
        action.connect_activate(move |_, _| {
            // Unpin by class (what makes this item pinned), not by the desktop id resolved
            // from it, which may differ from the id that was pinned.
            unpin_class(&class);
        });
        action_group.add_action(&action);
        menu.append(Some(&t!("dock-unpin")), Some("main.unpin"));
    }
}

fn add_launch_to_menu(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    app: &DesktopAppInfo,
) {
    let action = gio::SimpleAction::new("launch", None);
    let app = app.clone();
    action.connect_activate(move |_, _| {
        shell_apps::launch(&app);
    });
    action_group.add_action(&action);
    menu.append(Some(&t!("dock-launch")), Some("main.launch"));
}

fn add_app_actions_to_menu(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    app: &DesktopAppInfo,
) {
    let actions = app.list_actions();
    for (index, action_id) in actions.iter().enumerate() {
        let action_name = format!("action{}", index);
        let action = gio::SimpleAction::new(&action_name, None);
        let label = app.action_name(action_id).to_string();

        let app = app.clone();
        let action_id = action_id.clone();
        action.connect_activate(move |_, _| {
            app.launch_action(&action_id, None::<&gio::AppLaunchContext>);
        });
        action_group.add_action(&action);
        menu.append(Some(&label), Some(&format!("main.{}", action_name)));
    }
}

fn add_move_focused_window_to_menu(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    focused_window: &Window,
) {
    let mut workspaces = compositor_service().workspaces();
    if workspaces.len() <= 1 {
        return;
    }

    let action = gio::SimpleAction::new("move-focused", Some(glib::VariantTy::STRING));
    action.connect_activate(move |_, param| {
        if let Some(param) = param {
            let target = param.get::<String>().unwrap();
            let compositor = compositor_service();
            if let Some(workspace) = compositor
                .workspaces()
                .into_iter()
                .find(|ws| ws.id.as_str() == target)
            {
                tokio::spawn(async move {
                    if let Err(e) = compositor.move_focused_window_to(&workspace.id).await {
                        error!(error = %e, "Failed to move window to workspace");
                    }
                });
            }
        }
    });
    action_group.add_action(&action);

    workspaces.sort_by(Workspace::display_order);

    let submenu = gio::Menu::new();
    for workspace in &workspaces {
        if focused_window.workspaces.contains(&workspace.id) {
            continue;
        }
        let label = unambiguous_label(workspace, &workspaces);
        let item = gio::MenuItem::new(Some(&t!("dock-workspace-address", address = label)), None);
        item.set_action_and_target_value(
            Some("main.move-focused"),
            Some(&workspace.id.as_str().to_variant()),
        );
        submenu.append_item(&item);
    }

    let menu_item = gio::MenuItem::new(Some(&t!("dock-move-focused")), None);
    menu_item.set_submenu(Some(&submenu));
    menu.append_item(&menu_item);
}

/// The workspace's label, with its output if another workspace has the same one.
fn unambiguous_label(workspace: &Workspace, all: &[Workspace]) -> String {
    let ambiguous = all
        .iter()
        .any(|other| other.id != workspace.id && other.label == workspace.label);
    match &workspace.output {
        Some(output) if ambiguous => format!("{} ({output})", workspace.label),
        _ => workspace.label.clone(),
    }
}

fn add_close_focused_to_menu(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    focused_window: &Window,
) {
    let action = gio::SimpleAction::new("close-focused", None);
    let id = focused_window.id.clone();
    let app_id = focused_window.app_id.clone();
    action.connect_activate(move |_, _| {
        // OkShell's own windows are closed directly, not through the compositor.
        if shell_apps::close_shell_app(&app_id) {
            return;
        }
        close_window(id.clone());
    });
    action_group.add_action(&action);
    menu.append(Some(&t!("dock-close-focused")), Some("main.close-focused"));
}

fn add_quit_to_menu(menu: &gio::Menu, action_group: &gio::SimpleActionGroup, class: &str) {
    let action = gio::SimpleAction::new("quit", None);
    let class = class.to_string();
    action.connect_activate(move |_, _| {
        // OkShell's own windows are closed directly, not through the compositor.
        if shell_apps::close_shell_app(&class) {
            return;
        }
        for window in windows_of(&class) {
            close_window(window.id);
        }
    });
    action_group.add_action(&action);
    menu.append(Some(&t!("dock-quit")), Some("main.quit"));
}

fn add_window_details_to_menu(
    menu: &gio::Menu,
    action_group: &gio::SimpleActionGroup,
    class: &str,
) {
    for (index, window) in windows_of(class).into_iter().enumerate() {
        let action_name = format!("details{}", index);
        let action = gio::SimpleAction::new(&action_name, None);
        let id = window.id;
        action.connect_activate(move |_, _| focus_window(id.clone()));
        action_group.add_action(&action);
        let title = truncate_string(&window.title, MAX_MENU_ITEM_LENGTH);
        menu.append(Some(&title), Some(&format!("main.{}", action_name)));
    }
}

fn windows_of(class: &str) -> Vec<Window> {
    compositor_service()
        .windows()
        .into_iter()
        .filter(|w| w.app_id == class)
        .collect()
}

fn focus_window(id: WindowId) {
    tokio::spawn(async move {
        if let Err(e) = compositor_service().focus_window(&id).await {
            error!(error = %e, "Failed to focus window");
        }
    });
}

fn close_window(id: WindowId) {
    tokio::spawn(async move {
        if let Err(e) = compositor_service().close_window(&id).await {
            error!(error = %e, "Failed to close window");
        }
    });
}

/// Prefer the desktop file the item was pinned with; otherwise resolve from the class
/// (which includes OkShell's own settings window, which has no desktop file).
fn resolve_app_info(class: &str, pinned_desktop_id: Option<&str>) -> Option<DesktopAppInfo> {
    pinned_desktop_id
        .and_then(load_desktop_id)
        .or_else(|| shell_apps::app_info_for_class(class))
}

fn load_desktop_id(desktop_id: &str) -> Option<DesktopAppInfo> {
    DesktopAppInfo::new(desktop_id)
}
