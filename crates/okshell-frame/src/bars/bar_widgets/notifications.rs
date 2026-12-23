use crate::bars::click_actions::connect_click_actions;
use okshell_config::schema::bars::{NotificationsClickAction, NotificationsConfig};
use okshell_services::notification_service;
use okshell_utils::launch::run_shell_command;
use okshell_utils::notifications::{
    clear_all_notifications, spawn_dnd_watcher, spawn_notifications_watcher, toggle_do_not_disturb,
};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct NotificationsModel {
    orientation: Orientation,
    config: NotificationsConfig,
    icon_name: String,
}

#[derive(Debug)]
pub(crate) enum NotificationsInput {}

#[derive(Debug)]
pub(crate) enum NotificationsOutput {
    Clicked,
}

pub(crate) struct NotificationsInit {
    pub(crate) orientation: Orientation,
    pub(crate) config: NotificationsConfig,
}

#[derive(Debug)]
pub(crate) enum NotificationsCommandOutput {
    NotificationsChanged,
    DndChanged,
}

#[relm4::component(pub)]
impl Component for NotificationsModel {
    type Input = NotificationsInput;
    type Output = NotificationsOutput;
    type Init = NotificationsInit;
    type CommandOutput = NotificationsCommandOutput;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "notifications-bar-widget",
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            #[name="button"]
            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,

                #[name="image"]
                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_icon_name: Some(model.icon_name.as_str()),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_notifications_watcher(&sender, || NotificationsCommandOutput::NotificationsChanged);
        spawn_dnd_watcher(&sender, || NotificationsCommandOutput::DndChanged);

        let clicks = params.config.clicks.clone();
        let model = NotificationsModel {
            orientation: params.orientation,
            config: params.config,
            icon_name: "notification-symbolic".into(),
        };

        let widgets = view_output!();

        connect_click_actions(&widgets.button, clicks, move |click| match click.action {
            NotificationsClickAction::Nothing => {}
            NotificationsClickAction::OpenMenu => {
                sender
                    .output(NotificationsOutput::Clicked)
                    .unwrap_or_default();
            }
            NotificationsClickAction::ToggleDoNotDisturb => toggle_do_not_disturb(),
            NotificationsClickAction::ClearAll => {
                tokio::spawn(clear_all_notifications());
            }
            NotificationsClickAction::RunCommand => run_shell_command(&click.command),
        });

        ComponentParts { model, widgets }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NotificationsCommandOutput::NotificationsChanged
            | NotificationsCommandOutput::DndChanged => {
                let service = notification_service();
                if service.dnd.get() {
                    self.icon_name = "notification-disabled-symbolic".into();
                } else if !self.config.show_alert_dot || service.notifications.get().is_empty() {
                    self.icon_name = "notification-symbolic".into();
                } else {
                    self.icon_name = "notification-alert-symbolic".into();
                }
            }
        }

        self.update_view(widgets, sender);
    }
}
