use futures::StreamExt;
use okshell_common::{WatcherToken, watch_cancellable};
use okshell_i18n::t;
use okshell_services::compositor::CompositorEvent;
use okshell_services::compositor_service;
use relm4::gtk::gdk::prelude::MonitorExt;
use relm4::gtk::gio::prelude::ActionMapExt;
use relm4::gtk::glib::clone::Downgrade;
use relm4::gtk::glib::variant::ToVariant;
use relm4::gtk::prelude::{BoxExt, ButtonExt, PopoverExt, WidgetExt};
use relm4::gtk::{Orientation, gdk, gio};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::error;

#[derive(Debug)]
pub(crate) struct LayoutSwitcherModel {
    connector: String,
    orientation: Orientation,
    icon: String,
    watcher_token: WatcherToken,
}

#[derive(Debug)]
pub(crate) enum LayoutSwitcherInput {
    SetLayout(&'static str),
    RefreshIcon,
    SetIcon(String),
    SpawnLayoutWatcher,
}

#[derive(Debug)]
pub(crate) enum LayoutSwitcherOutput {}

pub(crate) struct LayoutSwitcherInit {
    pub(crate) orientation: Orientation,
    pub monitor: gdk::Monitor,
}

#[derive(Debug)]
pub(crate) enum LayoutSwitcherCommandOutput {
    WorkspaceChanged,
    LayoutChanged,
}

#[relm4::component(pub)]
impl Component for LayoutSwitcherModel {
    type CommandOutput = LayoutSwitcherCommandOutput;
    type Input = LayoutSwitcherInput;
    type Output = LayoutSwitcherOutput;
    type Init = LayoutSwitcherInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "layout-switcher-bar-widget",
            set_visible: compositor_service().capabilities().layouts,
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[name = "menu_button"]
            gtk::MenuButton {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                #[watch]
                set_icon_name: model.icon.as_str(),
                set_always_show_arrow: false,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_main_watcher(&sender);

        let model = LayoutSwitcherModel {
            connector: params.monitor.connector().unwrap_or_default().to_string(),
            orientation: params.orientation,
            icon: "layout-symbolic".to_string(),
            watcher_token: WatcherToken::new(),
        };

        let widgets = view_output!();

        let action_group = gio::SimpleActionGroup::new();
        let menu = gio::Menu::new();

        let layouts = [
            Self::add_layout(
                &sender,
                &menu,
                &action_group,
                "dwindle",
                &t!("layout-dwindle"),
                "layout-dwindle-symbolic",
            ),
            Self::add_layout(
                &sender,
                &menu,
                &action_group,
                "master",
                &t!("layout-master"),
                "layout-master-symbolic",
            ),
            Self::add_layout(
                &sender,
                &menu,
                &action_group,
                "scrolling",
                &t!("layout-scrolling"),
                "layout-scrolling-symbolic",
            ),
            Self::add_layout(
                &sender,
                &menu,
                &action_group,
                "monocle",
                &t!("layout-monocle"),
                "layout-monocle-symbolic",
            ),
        ];

        let popover = gtk::PopoverMenu::from_model_full(&menu, gtk::PopoverMenuFlags::NESTED);
        popover.set_has_arrow(false);

        for (custom_id, widget) in &layouts {
            popover.add_child(widget, custom_id);
        }

        widgets.menu_button.set_popover(Some(&popover));
        widgets
            .menu_button
            .insert_action_group("main", Some(&action_group));

        for (custom_id, button) in &layouts {
            popover.add_child(button, custom_id);
            let popover_weak = popover.downgrade();
            button.connect_clicked(move |_| {
                if let Some(p) = popover_weak.upgrade() {
                    p.popdown();
                }
            });
        }

        sender.input(LayoutSwitcherInput::SpawnLayoutWatcher);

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
            LayoutSwitcherInput::SetLayout(layout) => {
                let sender_clone = sender.clone();
                let connector = self.connector.clone();
                tokio::spawn(async move {
                    let compositor = compositor_service();

                    if let Some(workspace) = compositor.active_workspace_on(&connector)
                        && let Err(e) = compositor.set_layout(&workspace.id, layout).await
                    {
                        error!(error = %e, workspace = %workspace.id, "Failed set workspace layout");
                    }
                    // if there are no windows on the workspace, then the workspace's `layout` doesn't get updated
                    // so update the icon here as well
                    sender_clone.input(LayoutSwitcherInput::SetIcon(layout.to_string()));
                });
            }
            LayoutSwitcherInput::RefreshIcon => {
                let workspace = compositor_service().active_workspace_on(&self.connector);

                if let Some(layout) = workspace.and_then(|w| w.layout) {
                    sender.input(LayoutSwitcherInput::SetIcon(layout));
                }
            }
            LayoutSwitcherInput::SetIcon(layout) => match layout.as_str() {
                "dwindle" => {
                    self.icon = "layout-dwindle-symbolic".to_string();
                }
                "master" => {
                    self.icon = "layout-master-symbolic".to_string();
                }
                "scrolling" => {
                    self.icon = "layout-scrolling-symbolic".to_string();
                }
                "monocle" => {
                    self.icon = "layout-monocle-symbolic".to_string();
                }
                _ => {
                    self.icon = "layout-symbolic".to_string();
                }
            },
            LayoutSwitcherInput::SpawnLayoutWatcher => {
                let compositor = compositor_service();
                let layout_changes = compositor
                    .active_workspace_on(&self.connector)
                    .and_then(|workspace| compositor.watch_layout(&workspace.id));

                if let Some(layout_changes) = layout_changes {
                    let token = self.watcher_token.reset();
                    watch_cancellable!(sender, token, [layout_changes], |out| {
                        let _ = out.send(LayoutSwitcherCommandOutput::LayoutChanged);
                    });
                }
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            LayoutSwitcherCommandOutput::WorkspaceChanged => {
                sender.input(LayoutSwitcherInput::SpawnLayoutWatcher);
            }
            LayoutSwitcherCommandOutput::LayoutChanged => {
                sender.input(LayoutSwitcherInput::RefreshIcon);
            }
        }
    }
}

impl LayoutSwitcherModel {
    fn add_layout(
        sender: &ComponentSender<Self>,
        menu: &gio::Menu,
        action_group: &gio::SimpleActionGroup,
        id: &'static str,
        name: &str,
        icon_name: &str,
    ) -> (String, gtk::Button) {
        let action = gio::SimpleAction::new(id, None);
        let sender_clone = sender.clone();
        action.connect_activate(move |_, _| {
            let _ = sender_clone.input(LayoutSwitcherInput::SetLayout(id));
        });
        action_group.add_action(&action);

        let custom_id = format!("layout-{}", id);

        let item = gio::MenuItem::new(Some(name), Some(&format!("main.{}", id)));
        item.set_attribute_value("custom", Some(&custom_id.to_variant()));
        menu.append_item(&item);

        let row = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .spacing(8)
            .build();
        row.append(&gtk::Image::from_icon_name(icon_name));
        row.append(&gtk::Label::new(Some(name)));

        let button = gtk::Button::builder()
            .child(&row)
            .action_name(&format!("main.{}", id))
            .css_classes(["ok-button-surface"])
            .build();

        (custom_id, button)
    }

    fn spawn_main_watcher(sender: &ComponentSender<Self>) {
        sender.command(move |out, shutdown| async move {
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
                                let _ = out.send(LayoutSwitcherCommandOutput::WorkspaceChanged);
                            }
                            _ => {}
                        }
                    }
                }
            }
        });
    }
}
