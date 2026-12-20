use gtk4::glib::timeout_add_local_once;
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use okshell_common::box_with_resize::BoxWithResize;
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_common::notification::{
    NotificationInit, NotificationInput, NotificationModel, NotificationOutput,
};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::notifications::{NotificationPosition, NotificationsStoreFields};
use okshell_services::notification_service;
use okshell_utils::notifications::spawn_notification_popups_watcher;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::cairo::{RectangleInt, Region};
use relm4::gtk::prelude::{
    BoxExt, GtkWindowExt, NativeExt, ObjectExt, OrientableExt, SurfaceExt, WidgetExt,
};
use relm4::gtk::{RevealerTransitionType, gdk};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use wayle_notification::core::notification::Notification;
use wayle_notification::types::Urgency;

/// One popup on screen: the newest notification from an app, standing in for
/// that app's older popups.
#[derive(Debug, Clone)]
struct PopupGroup {
    key: GroupKey,
    /// The newest notification in the group, which the popup shows.
    notification: Arc<Notification>,
    /// How many older popups from the same app it stands in for.
    more: usize,
}

/// What popups are grouped by: the app's name, or nothing for apps that don't
/// give one and for important popups, which always get their own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum GroupKey {
    App(String),
    Single(u32),
}

fn group_key(notification: &Notification) -> GroupKey {
    if is_important(notification) {
        return GroupKey::Single(notification.id);
    }
    match notification.app_name.get() {
        Some(name) if !name.is_empty() => GroupKey::App(name),
        _ => GroupKey::Single(notification.id),
    }
}

/// Popups that stay until dismissed (`expire_timeout` of 0), and critical ones,
/// which the spec says shouldn't expire either.
fn is_important(notification: &Notification) -> bool {
    notification.expire_timeout.get() == Some(0)
        || matches!(notification.urgency.get(), Urgency::Critical)
}

/// What's remembered about each open group between updates.
#[derive(Debug, Default)]
struct GroupTracker {
    groups: HashMap<GroupKey, GroupHistory>,
    /// Hands out `opened` numbers, so later groups sort above earlier ones.
    next_opened: u64,
}

#[derive(Debug)]
struct GroupHistory {
    /// Every notification the group has had, for a "+N more" count that never
    /// drops as older popups time out.
    ids: HashSet<u32>,
    /// When the group opened. Groups are shown in this order, newest on top,
    /// so a popup stays in its place when its app sends another notification.
    opened: u64,
}

/// Groups `popups` (newest first) by app and keeps `max` groups: important ones
/// first, since a sticky popup that didn't fit would never be seen and never
/// leave, then the most recently active of the rest. The groups kept are shown
/// newest-opened on top. A group's history is dropped once none of its popups
/// are left.
fn group_popups(
    popups: &[Arc<Notification>],
    max: usize,
    tracker: &mut GroupTracker,
) -> Vec<PopupGroup> {
    let mut groups: Vec<PopupGroup> = Vec::new();
    for notification in popups {
        let key = group_key(notification);
        if !groups.iter().any(|group| group.key == key) {
            groups.push(PopupGroup {
                key: key.clone(),
                notification: notification.clone(),
                more: 0,
            });
        }
    }

    tracker
        .groups
        .retain(|key, _| groups.iter().any(|group| group.key == *key));
    // Oldest first, so a group's older members are counted toward it before
    // the newest, and groups that open together keep arrival order.
    for notification in popups.iter().rev() {
        let key = group_key(notification);
        let next_opened = &mut tracker.next_opened;
        let history = tracker.groups.entry(key).or_insert_with(|| {
            *next_opened += 1;
            GroupHistory {
                ids: HashSet::new(),
                opened: *next_opened,
            }
        });
        history.ids.insert(notification.id);
    }
    for group in groups.iter_mut() {
        group.more = tracker
            .groups
            .get(&group.key)
            .map_or(0, |history| history.ids.len().saturating_sub(1));
    }

    let mut important_left = groups
        .iter()
        .filter(|group| is_important(&group.notification))
        .count()
        .min(max);
    let mut others_left = max - important_left;
    let mut shown: Vec<PopupGroup> = groups
        .into_iter()
        .filter(|group| {
            let left = if is_important(&group.notification) {
                &mut important_left
            } else {
                &mut others_left
            };
            let keep = *left > 0;
            *left = left.saturating_sub(1);
            keep
        })
        .collect();
    shown.sort_by_key(|group| {
        std::cmp::Reverse(tracker.groups.get(&group.key).map_or(0, |h| h.opened))
    });
    shown
}

/// Closing a group's popup dismisses the notification it shows; this clears
/// the rest of the group's popups too, leaving them in the history.
fn dismiss_group(dismissed: &Notification) {
    let key = group_key(dismissed);
    let service = notification_service();
    for popup in service.popups.get() {
        if group_key(&popup) == key {
            service.dismiss_popup(popup.id);
        }
    }
}

pub struct PopupNotificationsModel {
    dynamic_box_controller: Controller<DynamicBoxModel<PopupGroup, GroupKey>>,
    window_margins: i32,
    max_popups: usize,
    groups: GroupTracker,
    _effects: EffectScope,
}

#[derive(Debug)]
pub enum PopupNotificationsInput {
    PositionChanged(NotificationPosition),
    WindowMarginEffect(i32),
    MaxPopupsEffect(u32),
}

#[derive(Debug)]
pub enum PopupNotificationsOutput {}

pub struct PopupNotificationsInit {
    pub monitor: gdk::Monitor,
}

#[derive(Debug)]
pub enum PopupNotificationsCommandOutput {
    NotificationsChanged,
}

#[relm4::component(pub)]
impl Component for PopupNotificationsModel {
    type CommandOutput = PopupNotificationsCommandOutput;
    type Input = PopupNotificationsInput;
    type Output = PopupNotificationsOutput;
    type Init = PopupNotificationsInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Window {
            set_css_classes: &["popup-notifications-window", "window-opacity"],
            set_decorated: false,
            set_visible: true,
            set_default_height: 1,

            // The window is a fixed size (full height) so it never has to be
            // resized while popups animate; see `update_input_region`.
            #[name = "content"]
            BoxWithResize::new() -> BoxWithResize {
                set_orientation: gtk::Orientation::Vertical,
                set_width_request: 400,
                set_valign: gtk::Align::Start,

                append = &model.dynamic_box_controller.widget().clone() {},
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = config_manager().config();

        let position = config
            .notifications()
            .notification_position()
            .get_untracked();

        root.init_layer_shell();
        root.set_monitor(Some(&params.monitor));
        root.set_namespace(Some("okshell-notifications"));
        root.set_layer(Layer::Overlay);
        root.set_exclusive_zone(0);
        set_position(position, &root);

        spawn_notification_popups_watcher(&sender, || {
            PopupNotificationsCommandOutput::NotificationsChanged
        });

        // Keyed by group, so a new notification from an app that already has a
        // popup updates that popup in place instead of replacing it.
        let notifications_dynamic_box_factory = DynamicBoxFactory::<PopupGroup, GroupKey> {
            id: Box::new(|group| group.key.clone()),
            create: Box::new(move |group| {
                let notification_controller = NotificationModel::builder()
                    .launch(NotificationInit {
                        notification: group.notification.clone(),
                    })
                    .connect_receiver(|_, msg| {
                        if let NotificationOutput::Dismissed(notification) = msg {
                            dismiss_group(&notification);
                        }
                    });
                notification_controller.emit(NotificationInput::SetMoreCount(group.more));

                Box::new(notification_controller) as Box<dyn GenericWidgetController>
            }),
            update: Some(Box::new(|controller, group| {
                if let Some(controller) = controller
                    .as_ref()
                    .downcast_ref::<Controller<NotificationModel>>()
                {
                    controller.emit(NotificationInput::SetNotification(
                        group.notification.clone(),
                    ));
                    controller.emit(NotificationInput::SetMoreCount(group.more));
                }
            })),
        };

        let notifications_dynamic_box_controller: Controller<
            DynamicBoxModel<PopupGroup, GroupKey>,
        > = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory: notifications_dynamic_box_factory,
                orientation: gtk::Orientation::Vertical,
                spacing: 10,
                transition_type: RevealerTransitionType::SlideDown,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: false,
            })
            .detach();

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let position = config.notifications().notification_position().get();
            sender_clone.input(PopupNotificationsInput::PositionChanged(position))
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .notifications()
                .popup_window_margins()
                .get();
            sender_clone.input(PopupNotificationsInput::WindowMarginEffect(value))
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().notifications().max_popups().get();
            sender_clone.input(PopupNotificationsInput::MaxPopupsEffect(value))
        });

        let model = PopupNotificationsModel {
            dynamic_box_controller: notifications_dynamic_box_controller,
            window_margins: config_manager()
                .config()
                .notifications()
                .popup_window_margins()
                .get_untracked(),
            max_popups: config_manager()
                .config()
                .notifications()
                .max_popups()
                .get_untracked() as usize,
            groups: GroupTracker::default(),
            _effects: effects,
        };

        let widgets = view_output!();

        let window = widgets.root.clone();
        widgets
            .content
            .connect_local("resized", false, move |values| {
                if let Ok(content) = values[0].get::<gtk::Widget>() {
                    update_input_region(&window, &content);
                }
                None
            });

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            PopupNotificationsInput::PositionChanged(pos) => {
                set_position(pos, root);
            }
            PopupNotificationsInput::WindowMarginEffect(margin) => {
                self.window_margins = margin;
                root.set_margin(Edge::Top, margin);
                root.set_margin(Edge::Left, margin);
                root.set_margin(Edge::Right, margin);
            }
            PopupNotificationsInput::MaxPopupsEffect(max) => {
                self.max_popups = max.max(1) as usize;
                self.show_popups(&notification_service().popups.get());
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            PopupNotificationsCommandOutput::NotificationsChanged => {
                let notifications = notification_service().popups.get();
                let empty = notifications.is_empty();
                self.show_popups(&notifications);

                if empty {
                    let root_clone = root.clone();
                    // wait out the 200ms slide-out, then unmap so the compositor
                    // drops the surface entirely instead of showing a stale buffer
                    timeout_add_local_once(Duration::from_millis(260), move || {
                        // a notification may have arrived during the wait — re-check
                        if notification_service().popups.get().is_empty() {
                            root_clone.set_visible(false);
                        }
                    });
                } else {
                    root.set_visible(true);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl PopupNotificationsModel {
    fn show_popups(&mut self, notifications: &[Arc<Notification>]) {
        let groups = group_popups(notifications, self.max_popups, &mut self.groups);
        self.dynamic_box_controller
            .emit(DynamicBoxInput::SetItems(groups));
    }
}

/// Lets clicks through everywhere but the popups. The window spans the whole
/// height of the monitor, so it doesn't have to be resized (a configure round
/// trip with the compositor, which makes popups stretch and jitter) each frame
/// a popup slides in or out.
fn update_input_region(window: &gtk::Window, content: &gtk::Widget) {
    let Some(surface) = window.surface() else {
        return;
    };
    let region = Region::create();
    if let Some(bounds) = content.compute_bounds(window) {
        let _ = region.union_rectangle(&RectangleInt::new(
            bounds.x().floor() as i32,
            bounds.y().floor() as i32,
            bounds.width().ceil() as i32,
            bounds.height().ceil() as i32,
        ));
    }
    surface.set_input_region(Some(&region));
}

/// Anchors to the top and bottom edges, so the window is always the full height
/// of the monitor, and to the side the popups go on.
fn set_position(position: NotificationPosition, root: &gtk::Window) {
    match position {
        NotificationPosition::Left => {
            root.set_anchor(Edge::Top, true);
            root.set_anchor(Edge::Bottom, true);
            root.set_anchor(Edge::Left, true);
            root.set_anchor(Edge::Right, false);
        }
        NotificationPosition::Right => {
            root.set_anchor(Edge::Top, true);
            root.set_anchor(Edge::Bottom, true);
            root.set_anchor(Edge::Left, false);
            root.set_anchor(Edge::Right, true);
        }
        NotificationPosition::Center => {
            root.set_anchor(Edge::Top, true);
            root.set_anchor(Edge::Bottom, true);
            root.set_anchor(Edge::Left, false);
            root.set_anchor(Edge::Right, false);
        }
    }
}
