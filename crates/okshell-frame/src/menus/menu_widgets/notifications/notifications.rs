use crate::menus::list_height::set_list_height;
use okshell_common::animated_list::{AnimatedList, AnimatedListInit};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_config::schema::menus::ListHeight;
use okshell_i18n::t;
use okshell_services::notification_service;
use okshell_utils::notification_widget::{NotificationInit, NotificationModel, NotificationOutput};
use okshell_utils::notifications::{spawn_dnd_watcher, spawn_notifications_watcher};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_notification::core::notification::Notification;

/// Space between the header and the content below it.
const HEADER_GAP: i32 = 12;

/// Space above each row; the first row's makes up the rest of `HEADER_GAP`.
const ROW_SPACING: i32 = 10;

pub(crate) struct NotificationsModel {
    /// Virtualized: the history has no cap, so only on-screen rows get widgets.
    list: AnimatedList<Arc<Notification>, u32>,
    empty_label_visible: bool,
    dnd: bool,
}

#[derive(Debug)]
pub(crate) enum NotificationsInput {
    ClearAllClicked,
    DndClicked,
    /// The menu holding this widget was shown or hidden.
    ParentRevealChanged(bool),
}

#[derive(Debug)]
pub(crate) enum NotificationsOutput {
    CloseMenu,
}

pub(crate) struct NotificationsInit {
    pub height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum NotificationsCommandOutput {
    NotificationsChanged,
    DndChanged,
}

#[relm4::component(pub)]
impl Component for NotificationsModel {
    type CommandOutput = NotificationsCommandOutput;
    type Input = NotificationsInput;
    type Output = NotificationsOutput;
    type Init = NotificationsInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "notifications-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            // Gaps are margins below: the list's share of the header gap lives
            // inside each row, so it collapses with the row (see `AnimatedList`).

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(NotificationsInput::DndClicked);
                    },
                    set_margin_end: 4,

                    gtk::Image {
                        #[watch]
                        set_icon_name: if model.dnd {
                            Some("notification-disabled-symbolic")
                        } else {
                            Some("notification-symbolic")
                        },
                    },
                },

                gtk::Label {
                    add_css_class: "label-medium-bold",
                    set_halign: gtk::Align::Start,
                    set_label: &t!("notification-history-title"),
                    set_hexpand: true,
                },

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    set_valign: gtk::Align::Center,
                    connect_clicked[sender] => move |_| {
                        sender.input(NotificationsInput::ClearAllClicked);
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        set_label: &t!("common-clear-all"),
                    },
                },
            },

            gtk::Label {
                add_css_class: "label-medium",
                #[watch]
                set_visible: model.empty_label_visible,
                set_margin_top: HEADER_GAP,
                set_label: &t!("common-empty"),
            },

            model.list.widget().clone() -> gtk::ScrolledWindow {
                set_margin_top: HEADER_GAP - ROW_SPACING,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_notifications_watcher(&sender, || NotificationsCommandOutput::NotificationsChanged);

        spawn_dnd_watcher(&sender, || NotificationsCommandOutput::DndChanged);

        let row_sender = sender.clone();
        let list = AnimatedList::new(AnimatedListInit {
            key: Box::new(|n: &Arc<Notification>| n.id),
            // A replaced notification keeps its id but is a new object.
            unchanged: Box::new(Arc::ptr_eq),
            create: Box::new(move |n| {
                let row_sender = row_sender.clone();
                let controller = NotificationModel::builder()
                    .launch(NotificationInit {
                        notification: n.clone(),
                    })
                    .connect_receiver(move |_, msg| match msg {
                        NotificationOutput::ActionActivated => {
                            let _ = row_sender.output(NotificationsOutput::CloseMenu);
                        }
                        NotificationOutput::Dismissed(_) => {}
                    });
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            row_spacing: ROW_SPACING,
            transition_duration_ms: 200,
        });

        let model = NotificationsModel {
            list,
            empty_label_visible: true,
            dnd: false,
        };

        set_list_height(model.list.widget(), params.height, 0);

        let widgets = view_output!();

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
            NotificationsInput::ClearAllClicked => {
                tokio::spawn(async move {
                    let _ = notification_service().dismiss_all().await;
                });
                let _ = sender.output(NotificationsOutput::CloseMenu);
            }
            NotificationsInput::DndClicked => {
                let service = notification_service();
                let dnd = service.dnd.get();

                service.set_dnd(!dnd);
            }
            NotificationsInput::ParentRevealChanged(revealed) => {
                // Newest notifications are at the top, so open on them.
                if revealed {
                    self.list.scroll_to_top();
                }
            }
        }

        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            NotificationsCommandOutput::NotificationsChanged => {
                let notifications = notification_service().notifications.get();
                self.empty_label_visible = notifications.is_empty();
                self.list.set_items(&notifications);
            }
            NotificationsCommandOutput::DndChanged => {
                let service = notification_service();
                self.dnd = service.dnd.get();
            }
        }

        self.update_view(widgets, sender);
    }
}
