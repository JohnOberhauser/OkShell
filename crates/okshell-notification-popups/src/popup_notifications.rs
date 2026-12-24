use gtk4::glib::{self, timeout_add_local_once};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::{
    GenericWidgetController, GenericWidgetControllerExtSafe,
};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::notifications::{NotificationPosition, NotificationsStoreFields};
use okshell_services::notification_service;
use okshell_utils::notification_widget::{
    NotificationInit, NotificationInput, NotificationModel, NotificationOutput,
};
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

/// Most popups an app gets. Past this, its newest popup turns into a group
/// that shows the latest notification and how many more it stands in for.
const SLOTS_PER_APP: u8 = 3;

/// One popup on screen.
#[derive(Debug, Clone)]
struct PopupGroup {
    key: GroupKey,
    /// The newest notification in the group, which the popup shows.
    notification: Arc<Notification>,
    /// How many other notifications the popup stands in for.
    more: usize,
}

/// Identifies a popup. Apps get up to `SLOTS_PER_APP` popups, one per slot;
/// apps that don't give a name, and important notifications, always get their
/// own.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GroupKey {
    Slot(String, u8),
    Single(u32),
}

/// Popups that stay until dismissed (`expire_timeout` of 0), and critical ones,
/// which the spec says shouldn't expire either.
fn is_important(notification: &Notification) -> bool {
    notification.expire_timeout.get() == Some(0)
        || matches!(notification.urgency.get(), Urgency::Critical)
}

/// The app a notification can share popups with, if any.
fn grouping_app(notification: &Notification) -> Option<String> {
    if is_important(notification) {
        return None;
    }
    notification.app_name.get().filter(|name| !name.is_empty())
}

/// What's remembered about each open popup between updates.
#[derive(Debug, Default)]
struct GroupTracker {
    groups: HashMap<GroupKey, GroupHistory>,
    /// The popup each notification was put in.
    assigned: HashMap<u32, GroupKey>,
    /// Hands out `opened` numbers, so later popups sort before earlier ones.
    next_opened: u64,
}

#[derive(Debug)]
struct GroupHistory {
    /// Every notification the popup has had, for a "+N more" count that never
    /// drops as older ones time out.
    ids: HashSet<u32>,
    /// When the popup opened. Popups are shown in this order, newest closest
    /// to the screen edge, so a popup stays in its place when its content
    /// changes.
    opened: u64,
}

impl GroupTracker {
    fn open(&mut self, key: GroupKey) {
        self.next_opened += 1;
        self.groups.insert(
            key,
            GroupHistory {
                ids: HashSet::new(),
                opened: self.next_opened,
            },
        );
    }

    /// Picks the popup a new notification goes in: a free slot of its app if
    /// there is one, else the app's group if it has one, else its newest popup,
    /// which becomes the group.
    fn assign(&mut self, notification: &Notification) -> GroupKey {
        let Some(app) = grouping_app(notification) else {
            let key = GroupKey::Single(notification.id);
            self.open(key.clone());
            return key;
        };
        let free = (0..SLOTS_PER_APP)
            .map(|slot| GroupKey::Slot(app.clone(), slot))
            .find(|key| !self.groups.contains_key(key));
        match free {
            Some(key) => {
                self.open(key.clone());
                key
            }
            None => (0..SLOTS_PER_APP)
                .map(|slot| GroupKey::Slot(app.clone(), slot))
                .max_by_key(|key| {
                    self.groups
                        .get(key)
                        .map_or((false, 0), |g| (g.ids.len() > 1, g.opened))
                })
                .expect("SLOTS_PER_APP is not 0"),
        }
    }

    fn opened(&self, key: &GroupKey) -> u64 {
        self.groups.get(key).map_or(0, |group| group.opened)
    }

    /// The notifications in `key`'s popup that are still up.
    fn live_ids(&self, key: &GroupKey, popups: &[Arc<Notification>]) -> Vec<u32> {
        let Some(group) = self.groups.get(key) else {
            return Vec::new();
        };
        popups
            .iter()
            .map(|popup| popup.id)
            .filter(|id| group.ids.contains(id))
            .collect()
    }
}

/// Sorts `popups` (newest first) into popups on screen and keeps `max` of them:
/// important ones first, since a sticky popup that didn't fit would never be
/// seen and never leave, then the most recently active of the rest. The ones
/// kept are returned newest-opened first. A popup is forgotten once none of its
/// notifications are left.
fn group_popups(
    popups: &[Arc<Notification>],
    max: usize,
    tracker: &mut GroupTracker,
) -> Vec<PopupGroup> {
    let live: HashSet<u32> = popups.iter().map(|popup| popup.id).collect();
    tracker.assigned.retain(|id, _| live.contains(id));
    let assigned = &tracker.assigned;
    tracker
        .groups
        .retain(|_, group| group.ids.iter().any(|id| assigned.contains_key(id)));

    // Oldest first, so slots fill in arrival order.
    for notification in popups.iter().rev() {
        if tracker.assigned.contains_key(&notification.id) {
            continue;
        }
        let key = tracker.assign(notification);
        if let Some(group) = tracker.groups.get_mut(&key) {
            group.ids.insert(notification.id);
        }
        tracker.assigned.insert(notification.id, key);
    }

    // Newest first: each popup shows the first of its notifications seen here.
    let mut groups: Vec<PopupGroup> = Vec::new();
    for notification in popups {
        let Some(key) = tracker.assigned.get(&notification.id) else {
            continue;
        };
        if groups.iter().any(|group| group.key == *key) {
            continue;
        }
        groups.push(PopupGroup {
            key: key.clone(),
            notification: notification.clone(),
            more: tracker
                .groups
                .get(key)
                .map_or(0, |group| group.ids.len().saturating_sub(1)),
        });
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
    shown.sort_by_key(|group| std::cmp::Reverse(tracker.opened(&group.key)));
    shown
}

pub struct PopupNotificationsModel {
    dynamic_box_controller: Controller<DynamicBoxModel<PopupGroup, GroupKey>>,
    position: NotificationPosition,
    window_margins: i32,
    max_popups: usize,
    groups: GroupTracker,
    hover: HoverState,
    _effects: EffectScope,
}

/// Keeps a popup up while the mouse is over it. wayle can only pause a
/// popup's timer and later resume what was left, so the timer is paused for
/// good on hover, and on leave a fresh full-length timer of our own takes over.
#[derive(Debug, Default)]
struct HoverState {
    /// The popup under the mouse.
    hovered: Option<GroupKey>,
    /// Notifications whose wayle timer is paused.
    paused: HashSet<u32>,
    /// Our timers for paused notifications whose popup the mouse has left.
    timers: HashMap<u32, glib::SourceId>,
}

#[derive(Debug)]
pub enum PopupNotificationsInput {
    PositionChanged(NotificationPosition),
    WindowMarginEffect(i32),
    MaxPopupsEffect(u32),
    /// A popup's close button was used: clear the rest of its notifications.
    PopupDismissed(GroupKey),
    PopupHovered(GroupKey),
    PopupUnhovered(GroupKey),
    /// The timer started when the mouse left a popup ran out.
    HoverTimerExpired(u32),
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
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_width_request: 400,
                set_valign: content_align(position),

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

        // Runs after GTK's own layout handler, so the popups are where they'll
        // be drawn. At the bottom they can move without changing size.
        root.connect_realize(|window| {
            let Some(surface) = window.surface() else {
                return;
            };
            let window = window.downgrade();
            surface.connect_layout(move |_, _, _| {
                if let Some(window) = window.upgrade()
                    && let Some(content) = window.child()
                {
                    update_input_region(&window, &content);
                }
            });
        });

        spawn_notification_popups_watcher(&sender, || {
            PopupNotificationsCommandOutput::NotificationsChanged
        });

        // Keyed by group, so a new notification from an app that already has a
        // popup updates that popup in place instead of replacing it.
        let popup_sender = sender.clone();
        let notifications_dynamic_box_factory = DynamicBoxFactory::<PopupGroup, GroupKey> {
            id: Box::new(|group| group.key.clone()),
            create: Box::new(move |group| {
                let popup_sender = popup_sender.clone();
                let key = group.key.clone();

                let motion = gtk::EventControllerMotion::new();
                let hover_sender = popup_sender.clone();
                let hover_key = key.clone();
                motion.connect_enter(move |_, _, _| {
                    hover_sender.input(PopupNotificationsInput::PopupHovered(hover_key.clone()));
                });
                let hover_sender = popup_sender.clone();
                let hover_key = key.clone();
                motion.connect_leave(move |_| {
                    hover_sender.input(PopupNotificationsInput::PopupUnhovered(hover_key.clone()));
                });

                let notification_controller = NotificationModel::builder()
                    .launch(NotificationInit {
                        notification: group.notification.clone(),
                    })
                    .connect_receiver(move |_, msg| {
                        if let NotificationOutput::Dismissed(_) = msg {
                            popup_sender
                                .input(PopupNotificationsInput::PopupDismissed(key.clone()));
                        }
                    });
                notification_controller.emit(NotificationInput::SetMoreCount(group.more));
                notification_controller.widget().add_controller(motion);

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
                transition_type: popup_transition(position),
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
            position,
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
            hover: HoverState::default(),
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            PopupNotificationsInput::PopupHovered(key) => {
                self.hover.hovered = Some(key.clone());
                let popups = notification_service().popups.get();
                for id in self.groups.live_ids(&key, &popups) {
                    if let Some(timer) = self.hover.timers.remove(&id) {
                        timer.remove();
                    }
                }
                self.pause_hovered(&popups);
            }
            PopupNotificationsInput::PopupUnhovered(key) => {
                if self.hover.hovered.as_ref() == Some(&key) {
                    self.hover.hovered = None;
                }
                let service = notification_service();
                let popups = service.popups.get();
                let default_ms = service.popup_duration.get();
                for id in self.groups.live_ids(&key, &popups) {
                    if !self.hover.paused.contains(&id) || self.hover.timers.contains_key(&id) {
                        continue;
                    }
                    let Some(duration) = popups
                        .iter()
                        .find(|popup| popup.id == id)
                        .and_then(|popup| popup_timeout(popup, default_ms))
                    else {
                        continue;
                    };
                    let sender = sender.clone();
                    let timer = glib::timeout_add_local_once(duration, move || {
                        sender.input(PopupNotificationsInput::HoverTimerExpired(id));
                    });
                    self.hover.timers.insert(id, timer);
                }
            }
            PopupNotificationsInput::HoverTimerExpired(id) => {
                // The source has run, so it's dropped here, not removed.
                if self.hover.timers.remove(&id).is_some() {
                    self.hover.paused.remove(&id);
                    notification_service().dismiss_popup(id);
                }
            }
            PopupNotificationsInput::PositionChanged(pos) => {
                self.position = pos;
                set_position(pos, root);
                widgets.content.set_valign(content_align(pos));
                self.dynamic_box_controller
                    .emit(DynamicBoxInput::SetTransitionType(popup_transition(pos)));
                // The order depends on the position.
                self.show_popups(&notification_service().popups.get());
            }
            PopupNotificationsInput::WindowMarginEffect(margin) => {
                self.window_margins = margin;
                root.set_margin(Edge::Top, margin);
                root.set_margin(Edge::Bottom, margin);
                root.set_margin(Edge::Left, margin);
                root.set_margin(Edge::Right, margin);
            }
            PopupNotificationsInput::PopupDismissed(key) => {
                // Closing dismisses the notification the popup shows; the rest
                // leave the popups but stay in the history.
                let service = notification_service();
                for id in self.groups.live_ids(&key, &service.popups.get()) {
                    service.dismiss_popup(id);
                }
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
    /// Pauses wayle's timer for every notification in the popup under the
    /// mouse that isn't paused yet.
    fn pause_hovered(&mut self, popups: &[Arc<Notification>]) {
        let Some(key) = self.hover.hovered.clone() else {
            return;
        };
        let service = notification_service();
        for id in self.groups.live_ids(&key, popups) {
            if self.hover.paused.insert(id) {
                service.inhibit_popup(id);
            }
        }
    }

    fn show_popups(&mut self, notifications: &[Arc<Notification>]) {
        let mut groups = group_popups(notifications, self.max_popups, &mut self.groups);
        // Newest closest to the screen edge.
        if self.position.is_bottom() {
            groups.reverse();
        }

        // Forget notifications that are gone, and pause any that just joined
        // the popup under the mouse.
        let live: HashSet<u32> = notifications.iter().map(|popup| popup.id).collect();
        self.hover.paused.retain(|id| live.contains(id));
        let gone: Vec<u32> = self
            .hover
            .timers
            .keys()
            .filter(|id| !live.contains(id))
            .copied()
            .collect();
        for id in gone {
            if let Some(timer) = self.hover.timers.remove(&id) {
                timer.remove();
            }
        }
        if self
            .hover
            .hovered
            .as_ref()
            .is_some_and(|key| !groups.iter().any(|group| group.key == *key))
        {
            self.hover.hovered = None;
        }
        self.pause_hovered(notifications);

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

/// How long a popup stays up, the way wayle works it out: the popup duration,
/// or the notification's own timeout if that's shorter. `None` if it stays
/// until dismissed.
fn popup_timeout(notification: &Notification, default_ms: u32) -> Option<Duration> {
    match notification.expire_timeout.get() {
        Some(0) => None,
        Some(ms) => Some(Duration::from_millis(default_ms.min(ms) as u64)),
        None => Some(Duration::from_millis(default_ms as u64)),
    }
}

/// Which end of the window the popups stack up from.
fn content_align(position: NotificationPosition) -> gtk::Align {
    if position.is_bottom() {
        gtk::Align::End
    } else {
        gtk::Align::Start
    }
}

/// Popups slide in from the screen edge they stack up from.
fn popup_transition(position: NotificationPosition) -> RevealerTransitionType {
    if position.is_bottom() {
        RevealerTransitionType::SlideUp
    } else {
        RevealerTransitionType::SlideDown
    }
}

/// Anchors to the top and bottom edges, so the window is always the full height
/// of the monitor, and to the side the popups go on.
fn set_position(position: NotificationPosition, root: &gtk::Window) {
    let (left, right) = match position {
        NotificationPosition::TopLeft | NotificationPosition::BottomLeft => (true, false),
        NotificationPosition::TopCenter | NotificationPosition::BottomCenter => (false, false),
        NotificationPosition::TopRight | NotificationPosition::BottomRight => (false, true),
    };
    root.set_anchor(Edge::Top, true);
    root.set_anchor(Edge::Bottom, true);
    root.set_anchor(Edge::Left, left);
    root.set_anchor(Edge::Right, right);
}
