use crate::notification_icons::NotificationIcons;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::general::GeneralStoreFields;
use okshell_i18n::t;
use reactive_graph::traits::{Get, GetUntracked};
use relm4::gtk::pango;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk, once_cell};
use std::sync::Arc;
use time::format_description::parse_borrowed;
use time::{OffsetDateTime, UtcOffset};
use wayle_notification::core::notification::Notification;

static TIME_FORMAT_24: once_cell::sync::Lazy<Vec<time::format_description::FormatItem<'static>>> =
    once_cell::sync::Lazy::new(|| {
        parse_borrowed::<2>("[hour repr:24 padding:zero]:[minute padding:zero]").unwrap()
    });

static TIME_FORMAT_12: once_cell::sync::Lazy<Vec<time::format_description::FormatItem<'static>>> =
    once_cell::sync::Lazy::new(|| {
        parse_borrowed::<2>("[hour repr:12 padding:zero]:[minute padding:zero] [period case:lower]")
            .unwrap()
    });

#[derive(Debug)]
pub struct NotificationModel {
    notification: Arc<Notification>,
    time: String,
    format_24_h: bool,
    /// Other notifications this one stands in for (grouped popups).
    more: usize,
    icons: NotificationIcons,
    _effects: EffectScope,
}

#[derive(Debug)]
pub enum NotificationInput {
    CloseClicked,
    ChangeTimeFormat(bool),
    /// Shows "+N more" for notifications grouped under this one; 0 hides it.
    SetMoreCount(usize),
    /// Shows a different notification in this widget, in place.
    SetNotification(Arc<Notification>),
}

#[derive(Debug)]
pub enum NotificationOutput {
    ActionActivated,
    /// The close button dismissed this notification.
    Dismissed(Arc<Notification>),
}

pub struct NotificationInit {
    pub notification: Arc<Notification>,
}

#[derive(Debug)]
pub enum NotificationCommandOutput {}

#[relm4::component(pub)]
impl Component for NotificationModel {
    type CommandOutput = NotificationCommandOutput;
    type Input = NotificationInput;
    type Output = NotificationOutput;
    type Init = NotificationInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "notification",
            set_orientation: gtk::Orientation::Vertical,
            set_hexpand: true,
            set_spacing: 8,

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                append: model.icons.app_icon(),

                gtk::Label {
                    add_css_class: "label-small-bold-variant",
                    #[watch]
                    set_label: model.notification.app_name.get().unwrap_or("".to_string()).as_str(),
                    set_hexpand: true,
                    set_xalign: 0.0,
                },

                gtk::Label {
                    add_css_class: "label-small",
                    #[watch]
                    set_label: model.time.as_str(),
                },

                gtk::Button {
                    add_css_class: "ok-button-surface",
                    set_margin_start: 4,
                    set_hexpand: false,
                    set_vexpand: false,
                    connect_clicked[sender] => move |_| {
                        sender.input(NotificationInput::CloseClicked);
                    },

                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("close-symbolic"),
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 10,

                append: model.icons.picture(),

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,
                    set_hexpand: true,

                    gtk::Label {
                        add_css_class: "label-medium-bold",
                        #[watch]
                        set_label: model.notification.summary.get().as_str(),
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_wrap_mode: pango::WrapMode::WordChar,
                        set_width_chars: 20,
                        set_max_width_chars: 40,
                    },

                    gtk::Label {
                        add_css_class: "label-small",
                        #[watch]
                        set_label: model.notification.body.get().unwrap_or("".to_string()).as_str(),
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_wrap_mode: pango::WrapMode::WordChar,
                        set_width_chars: 20,
                        set_max_width_chars: 40,
                    },
                },
            },

            // Slides open rather than popping in, so the popup grows smoothly.
            gtk::Revealer {
                set_transition_type: gtk::RevealerTransitionType::SlideDown,
                set_transition_duration: 200,
                #[watch]
                set_reveal_child: model.more > 0,

                gtk::Label {
                    add_css_class: "label-small-bold-variant",
                    set_xalign: 0.0,
                    #[watch]
                    set_label: &t!("notification-more", count = model.more),
                },
            },

            #[name = "actions_container"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 4,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_config = okshell_config::config_manager::config_manager().config();

        let format_24_h = base_config
            .clone()
            .general()
            .clock_format_24_h()
            .get_untracked();

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = base_config.clone();
            let format_24_h = config.general().clock_format_24_h().get();
            sender_clone.input(NotificationInput::ChangeTimeFormat(format_24_h));
        });

        let model = NotificationModel {
            time: format_time(&params.notification, format_24_h),
            icons: NotificationIcons::new(&params.notification),
            notification: params.notification,
            format_24_h,
            more: 0,
            _effects: effects,
        };

        let widgets = view_output!();

        model.build_actions(&widgets.actions_container, &sender);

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
            NotificationInput::CloseClicked => {
                let notification = self.notification.clone();
                notification.dismiss();
                let _ = sender.output(NotificationOutput::Dismissed(notification));
            }
            NotificationInput::SetMoreCount(more) => {
                self.more = more;
            }
            NotificationInput::SetNotification(notification) => {
                if !Arc::ptr_eq(&self.notification, &notification) {
                    self.icons.set_notification(&notification);
                    self.notification = notification;
                    self.time = format_time(&self.notification, self.format_24_h);
                    self.build_actions(&widgets.actions_container, &sender);
                }
            }
            NotificationInput::ChangeTimeFormat(format_24_h) => {
                self.format_24_h = format_24_h;
                self.time = format_time(&self.notification, format_24_h);
            }
        }

        self.update_view(widgets, sender);
    }
}

impl NotificationModel {
    /// Fills `container` with a button for each of the notification's actions,
    /// replacing any already there.
    fn build_actions(&self, container: &gtk::Box, sender: &ComponentSender<Self>) {
        while let Some(child) = container.first_child() {
            container.remove(&child);
        }

        let actions = self.notification.actions.get();
        let has_other_actions = actions.iter().any(|a| a.id != "default");

        for action in actions.iter() {
            // "default" only gets a button when it's the only action.
            if action.id == "default" && has_other_actions {
                continue;
            }

            let label = if action.id == "default" || action.label.trim().is_empty() {
                t!("notification-action-open")
            } else {
                action.label.clone()
            };

            let btn = gtk::Button::with_label(&label);
            btn.add_css_class("ok-button-primary");

            let notification = self.notification.clone();
            let key = action.id.clone();
            let sender_clone = sender.clone();
            btn.connect_clicked(move |_| {
                let notification = notification.clone();
                let key = key.clone();
                let sender_clone = sender_clone.clone();
                tokio::spawn(async move {
                    let _ = notification.invoke(&key).await;
                    let _ = sender_clone.output(NotificationOutput::ActionActivated);
                });
            });

            container.append(&btn);
        }
    }
}

fn format_time(notification: &Notification, format_24_h: bool) -> String {
    let timestamp = notification.timestamp.get();
    let local_offset = UtcOffset::current_local_offset().unwrap_or(UtcOffset::UTC);

    let odt = OffsetDateTime::from_unix_timestamp(timestamp.timestamp())
        .unwrap()
        .replace_nanosecond(timestamp.timestamp_subsec_nanos())
        .unwrap()
        .to_offset(local_offset);

    if format_24_h {
        odt.format(&TIME_FORMAT_24).unwrap()
    } else {
        odt.format(&TIME_FORMAT_12).unwrap()
    }
}
