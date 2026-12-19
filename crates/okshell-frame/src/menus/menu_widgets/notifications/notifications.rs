use okshell_common::notification::{NotificationInit, NotificationModel, NotificationOutput};
use okshell_i18n::t;
use okshell_services::notification_service;
use okshell_utils::notifications::{spawn_dnd_watcher, spawn_notifications_watcher};
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use wayle_notification::core::notification::Notification;

/// Live row components, keyed by the list item they're bound to. The history
/// can be long, so rows are virtualized: only the ones on screen (plus a few
/// spare) have a component at any time.
/// Length of the slide/fade when a row is added or dismissed while the menu is open.
const ROW_ANIMATION_MS: u32 = 200;

/// Space between the header and the content below it.
const HEADER_GAP: i32 = 12;

/// Space above each row. It's a margin on the row's content, inside its
/// revealer, so it shrinks with the row as it slides out and nothing jumps
/// when the row is finally removed. The first row's spacing makes up the rest
/// of `HEADER_GAP`.
const ROW_SPACING: i32 = 10;

/// A notification in the list store, plus its animation state.
struct Row {
    notification: Arc<Notification>,
    /// Added while the menu was open: slide in when first bound.
    entering: Cell<bool>,
    /// Dismissed and collapsing; removed from the store when the animation ends.
    exiting: Cell<bool>,
    /// The row's revealer while the item is bound (on screen).
    revealer: RefCell<Option<glib::WeakRef<gtk::Revealer>>>,
}

type RowControllers = Rc<RefCell<HashMap<gtk::ListItem, Controller<NotificationModel>>>>;

pub(crate) struct NotificationsModel {
    /// Items are `BoxedAnyObject`s holding a `Row`.
    store: gio::ListStore,
    _rows: RowControllers,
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

pub(crate) struct NotificationsInit {}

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
            // inside each row, so it collapses with the row (see `ROW_SPACING`).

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

            #[name = "scrolled_window"]
            gtk::ScrolledWindow {
                set_margin_top: HEADER_GAP - ROW_SPACING,
                set_vscrollbar_policy: gtk::PolicyType::Automatic,
                set_hscrollbar_policy: gtk::PolicyType::Never,
                set_propagate_natural_height: true,
                set_propagate_natural_width: false,

                #[name = "list_view"]
                gtk::ListView {
                    add_css_class: "notifications-list",
                    set_orientation: gtk::Orientation::Vertical,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        spawn_notifications_watcher(&sender, || NotificationsCommandOutput::NotificationsChanged);

        spawn_dnd_watcher(&sender, || NotificationsCommandOutput::DndChanged);

        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let rows: RowControllers = Rc::default();
        let factory = build_row_factory(&rows, &sender);

        let model = NotificationsModel {
            store,
            _rows: rows,
            empty_label_visible: true,
            dnd: false,
        };

        let widgets = view_output!();

        widgets
            .list_view
            .set_model(Some(&gtk::NoSelection::new(Some(model.store.clone()))));
        widgets.list_view.set_factory(Some(&factory));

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
                    scroll_to_top(&widgets.list_view, &self.store);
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
                // The list keeps the item at the top of the view in place, so a
                // notification added above it would land out of sight. If the
                // view was at the top, keep it there; if it was scrolled down,
                // leave it alone rather than moving the list under the reader.
                let was_at_top = widgets.scrolled_window.vadjustment().value() < 1.0;
                sync_store(&self.store, &notifications, widgets.list_view.is_mapped());
                if was_at_top {
                    scroll_to_top(&widgets.list_view, &self.store);
                }
            }
            NotificationsCommandOutput::DndChanged => {
                let service = notification_service();
                self.dnd = service.dnd.get();
            }
        }

        self.update_view(widgets, sender);
    }
}

fn build_row_factory(
    rows: &RowControllers,
    sender: &ComponentSender<NotificationsModel>,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        // Rows are just containers; the buttons inside them stay focusable.
        item.set_activatable(false);
        item.set_selectable(false);
        item.set_focusable(false);

        let revealer = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideDown)
            .transition_duration(ROW_ANIMATION_MS)
            .reveal_child(true)
            .build();
        revealer.add_css_class("notification-row-revealer");
        item.set_child(Some(&revealer));
    });

    let bind_rows = rows.clone();
    let sender = sender.clone();
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() else {
            return;
        };
        let Some(revealer) = item.child().and_downcast::<gtk::Revealer>() else {
            return;
        };
        let row = object.borrow::<Row>();

        let controller = NotificationModel::builder()
            .launch(NotificationInit {
                notification: row.notification.clone(),
            })
            .forward(sender.output_sender(), |msg| match msg {
                NotificationOutput::ActionActivated => NotificationsOutput::CloseMenu,
            });
        let content = controller.widget().clone();
        content.set_margin_top(ROW_SPACING);
        revealer.set_child(Some(&content));
        row.revealer.replace(Some(revealer.downgrade()));

        if row.exiting.get() {
            show_now(&revealer, false);
        } else if row.entering.replace(false) {
            show_now(&revealer, false);
            // Start on the next idle so the collapsed state is laid out first.
            glib::idle_add_local_once(move || {
                // The row may have been recycled for another item meanwhile.
                if revealer.child().as_ref() == Some(content.upcast_ref()) {
                    revealer.remove_css_class("hidden");
                    revealer.set_reveal_child(true);
                }
            });
        } else {
            show_now(&revealer, true);
        }

        bind_rows.borrow_mut().insert(item.clone(), controller);
    });

    let unbind_rows = rows.clone();
    factory.connect_unbind(move |_, item| release_row(&unbind_rows, item));

    let teardown_rows = rows.clone();
    factory.connect_teardown(move |_, item| release_row(&teardown_rows, item));

    factory
}

fn scroll_to_top(list_view: &gtk::ListView, store: &gio::ListStore) {
    if store.n_items() > 0 {
        list_view.scroll_to(0, gtk::ListScrollFlags::NONE, None);
    }
}

/// Shows or hides a (possibly recycled) row's revealer without animating.
fn show_now(revealer: &gtk::Revealer, shown: bool) {
    revealer.set_transition_duration(0);
    revealer.set_reveal_child(shown);
    revealer.set_transition_duration(ROW_ANIMATION_MS);
    if shown {
        revealer.remove_css_class("hidden");
    } else {
        revealer.add_css_class("hidden");
    }
}

fn release_row(rows: &RowControllers, item: &glib::Object) {
    let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
        return;
    };
    if let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() {
        object.borrow::<Row>().revealer.replace(None);
    }
    if let Some(revealer) = item.child().and_downcast::<gtk::Revealer>() {
        revealer.set_child(gtk::Widget::NONE);
    }
    rows.borrow_mut().remove(item);
}

fn new_row(notification: &Arc<Notification>, entering: bool) -> glib::BoxedAnyObject {
    glib::BoxedAnyObject::new(Row {
        notification: notification.clone(),
        entering: Cell::new(entering),
        exiting: Cell::new(false),
        revealer: RefCell::new(None),
    })
}

fn row_at(store: &gio::ListStore, i: u32) -> Option<glib::BoxedAnyObject> {
    store.item(i).and_downcast::<glib::BoxedAnyObject>()
}

/// Brings `store` in line with `items` with as few changes as possible, so rows
/// that didn't change keep their widgets (and the scroll position holds).
///
/// With `animate` (the list is on screen), new rows slide in and dismissed rows
/// that are on screen slide out before they leave the store.
fn sync_store(store: &gio::ListStore, items: &[Arc<Notification>], animate: bool) {
    if store.n_items() == 0 && !animate {
        let objects: Vec<glib::BoxedAnyObject> = items.iter().map(|n| new_row(n, false)).collect();
        store.splice(0, 0, &objects);
        return;
    }

    let exiting = |i: u32| row_at(store, i).is_some_and(|o| o.borrow::<Row>().exiting.get());
    let id_at = |i: u32| row_at(store, i).map(|o| o.borrow::<Row>().notification.id);

    // Drop what's gone, back to front so indices stay valid.
    let wanted: HashSet<u32> = items.iter().map(|n| n.id).collect();
    for i in (0..store.n_items()).rev() {
        let Some(object) = row_at(store, i) else {
            store.remove(i);
            continue;
        };
        let revealer = {
            let row = object.borrow::<Row>();
            if row.exiting.get() || wanted.contains(&row.notification.id) {
                continue;
            }
            row.revealer.borrow().as_ref().and_then(|r| r.upgrade())
        };
        match revealer.filter(|_| animate) {
            Some(revealer) => start_exit(store, &object, &revealer),
            None => store.remove(i),
        }
    }

    // Walk the wanted order, skipping rows on their way out, inserting new items
    // and fixing moved or replaced ones.
    let mut entered = Vec::new();
    let mut pos = 0;
    for wanted in items {
        while pos < store.n_items() && exiting(pos) {
            pos += 1;
        }
        let current = row_at(store, pos);
        let (same, same_id) = current.as_ref().map_or((false, false), |o| {
            let row = o.borrow::<Row>();
            (
                Arc::ptr_eq(&row.notification, wanted),
                row.notification.id == wanted.id,
            )
        });

        if same {
            // Already in place.
        } else if same_id {
            store.splice(pos, 1, &[new_row(wanted, false)]);
        } else {
            let later =
                (pos + 1..store.n_items()).find(|&j| !exiting(j) && id_at(j) == Some(wanted.id));
            match later.and_then(|j| row_at(store, j).map(|o| (j, o))) {
                Some((j, moved)) => {
                    store.remove(j);
                    store.insert(pos, &moved);
                }
                None => {
                    let object = new_row(wanted, animate);
                    store.insert(pos, &object);
                    if animate {
                        entered.push(object);
                    }
                }
            }
        }
        pos += 1;
    }

    // Leftovers are only possible if the service ever lists an id twice.
    for i in (pos..store.n_items()).rev() {
        if !exiting(i) {
            store.remove(i);
        }
    }

    // A new row that's off screen (scrolled away) shouldn't slide in later when
    // it's scrolled to.
    if !entered.is_empty() {
        glib::timeout_add_local_once(Duration::from_millis(ROW_ANIMATION_MS as u64), move || {
            for object in entered {
                object.borrow::<Row>().entering.set(false);
            }
        });
    }
}

fn start_exit(store: &gio::ListStore, object: &glib::BoxedAnyObject, revealer: &gtk::Revealer) {
    object.borrow::<Row>().exiting.set(true);
    revealer.add_css_class("hidden");
    revealer.set_reveal_child(false);

    let store = store.clone();
    let object = object.clone();
    glib::timeout_add_local_once(Duration::from_millis(ROW_ANIMATION_MS as u64), move || {
        if let Some(i) = store.find(&object) {
            store.remove(i);
        }
    });
}
