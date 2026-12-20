//! A virtualized, animated list for long histories (notifications, clipboard).
//!
//! Wraps a `gtk::ListView` in a `gtk::ScrolledWindow`. Only the rows on screen
//! (plus a few spare) have a widget, so opening a menu costs the same with 5
//! items or 500. On top of that it adds what `DynamicBox` gave the old lists:
//!
//! - Items added while the list is on screen slide in; items removed while on
//!   screen slide out before they leave the store. Everything else (rows
//!   scrolling into view, changes while the menu is hidden) is instant.
//! - Updates are diffed by key, so unchanged rows keep their widgets and the
//!   scroll position holds.
//! - If the view is at the top when items change, it stays at the top, so an
//!   item added above the first visible row doesn't land out of sight.
//!
//! Spacing between rows is a margin on each row's content, inside its revealer,
//! so it collapses with the row and nothing jumps when the row is removed. The
//! first row has that margin too: place the list `row_spacing` closer to
//! whatever is above it than you would otherwise.

use crate::dynamic_box::generic_widget_controller::GenericWidgetController;
use relm4::gtk::prelude::*;
use relm4::gtk::{self, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::rc::Rc;
use std::time::Duration;

/// Builds the widget for an on-screen row.
pub type CreateRow<T> = Box<dyn Fn(&T) -> Box<dyn GenericWidgetController>>;

/// Whether two items with the same key are the same version.
pub type Unchanged<T> = Box<dyn Fn(&T, &T) -> bool>;

pub struct AnimatedListInit<T, K> {
    /// Stable identity of an item.
    pub key: Box<dyn Fn(&T) -> K>,
    /// Whether two items with the same key are the same version. If not, the
    /// row is rebuilt in place (no animation).
    pub unchanged: Unchanged<T>,
    /// Builds the widget for a row as it comes on screen. Dropped when the row
    /// goes off screen, so keep it cheap and cache anything costly outside.
    pub create: CreateRow<T>,
    /// Space above each row.
    pub row_spacing: i32,
    /// Length of the slide/fade for added and removed rows.
    pub transition_duration_ms: u32,
}

/// An item in the store, plus its animation state.
struct Row<T> {
    item: T,
    /// Added while the list was on screen: slide in when first bound.
    entering: Cell<bool>,
    /// Removed and collapsing; leaves the store when the animation ends.
    exiting: Cell<bool>,
    /// The row's revealer while the item is bound (on screen).
    revealer: RefCell<Option<glib::WeakRef<gtk::Revealer>>>,
}

/// Live row widgets, keyed by the list item they're bound to.
type RowControllers = Rc<RefCell<HashMap<gtk::ListItem, Box<dyn GenericWidgetController>>>>;

pub struct AnimatedList<T: 'static, K> {
    scrolled_window: gtk::ScrolledWindow,
    list_view: gtk::ListView,
    /// Items are `BoxedAnyObject`s holding a `Row<T>`.
    store: gio::ListStore,
    key: Box<dyn Fn(&T) -> K>,
    unchanged: Unchanged<T>,
    duration_ms: u32,
    _rows: RowControllers,
}

impl<T: Clone + 'static, K: Eq + Hash + 'static> AnimatedList<T, K> {
    pub fn new(init: AnimatedListInit<T, K>) -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let rows: RowControllers = Rc::default();
        let factory = build_factory::<T>(
            &rows,
            init.create,
            init.row_spacing,
            init.transition_duration_ms,
        );

        let list_view = gtk::ListView::new(
            Some(gtk::NoSelection::new(Some(store.clone()))),
            Some(factory),
        );
        list_view.add_css_class("animated-list");

        // The window reports almost no minimum height, so a parent with less
        // room than the whole list (a menu on a short screen) gives it a fixed
        // height and the list view only builds the rows that fit.
        let scrolled_window = gtk::ScrolledWindow::builder()
            .vscrollbar_policy(gtk::PolicyType::Automatic)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .propagate_natural_height(true)
            .propagate_natural_width(false)
            .child(&list_view)
            .build();

        Self {
            scrolled_window,
            list_view,
            store,
            key: init.key,
            unchanged: init.unchanged,
            duration_ms: init.transition_duration_ms,
            _rows: rows,
        }
    }

    /// The widget to place in a layout.
    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.scrolled_window
    }

    pub fn scroll_to_top(&self) {
        if self.store.n_items() > 0 {
            self.list_view
                .scroll_to(0, gtk::ListScrollFlags::NONE, None);
        }
    }

    /// Replaces the contents with `items`, animating the difference if the list
    /// is on screen.
    pub fn set_items(&self, items: &[T]) {
        // The list view keeps the item at the top of the view in place, so an
        // item added above it would land out of sight. If the view was at the
        // top, keep it there; if it was scrolled down, leave it alone rather
        // than moving the list under the reader.
        let was_at_top = self.scrolled_window.vadjustment().value() < 1.0;
        self.sync(items, self.list_view.is_mapped());
        if was_at_top {
            self.scroll_to_top();
        }
    }

    fn row_at(&self, i: u32) -> Option<glib::BoxedAnyObject> {
        self.store.item(i).and_downcast::<glib::BoxedAnyObject>()
    }

    fn exiting(&self, i: u32) -> bool {
        self.row_at(i)
            .is_some_and(|o| o.borrow::<Row<T>>().exiting.get())
    }

    fn key_at(&self, i: u32) -> Option<K> {
        self.row_at(i)
            .map(|o| (self.key)(&o.borrow::<Row<T>>().item))
    }

    /// Brings the store in line with `items` with as few changes as possible.
    fn sync(&self, items: &[T], animate: bool) {
        let store = &self.store;
        if store.n_items() == 0 && !animate {
            let objects: Vec<glib::BoxedAnyObject> =
                items.iter().map(|item| new_row(item, false)).collect();
            store.splice(0, 0, &objects);
            return;
        }

        // Drop what's gone, back to front so indices stay valid.
        let wanted: HashSet<K> = items.iter().map(|item| (self.key)(item)).collect();
        for i in (0..store.n_items()).rev() {
            let Some(object) = self.row_at(i) else {
                store.remove(i);
                continue;
            };
            let revealer = {
                let row = object.borrow::<Row<T>>();
                if row.exiting.get() || wanted.contains(&(self.key)(&row.item)) {
                    continue;
                }
                row.revealer.borrow().as_ref().and_then(|r| r.upgrade())
            };
            match revealer.filter(|_| animate) {
                Some(revealer) => self.start_exit(&object, &revealer),
                None => store.remove(i),
            }
        }

        // Walk the wanted order, skipping rows on their way out, inserting new
        // items and fixing moved or changed ones.
        let mut entered = Vec::new();
        let mut pos = 0;
        for item in items {
            while pos < store.n_items() && self.exiting(pos) {
                pos += 1;
            }
            let key = (self.key)(item);
            let (unchanged, same_key) = self.row_at(pos).map_or((false, false), |o| {
                let row = o.borrow::<Row<T>>();
                if (self.key)(&row.item) == key {
                    ((self.unchanged)(&row.item, item), true)
                } else {
                    (false, false)
                }
            });

            if unchanged {
                // Already in place.
            } else if same_key {
                store.splice(pos, 1, &[new_row(item, false)]);
            } else {
                let later = (pos + 1..store.n_items())
                    .find(|&j| !self.exiting(j) && self.key_at(j).as_ref() == Some(&key));
                match later.and_then(|j| self.row_at(j).map(|o| (j, o))) {
                    Some((j, moved)) => {
                        store.remove(j);
                        store.insert(pos, &moved);
                    }
                    None => {
                        let object = new_row(item, animate);
                        store.insert(pos, &object);
                        if animate {
                            entered.push(object);
                        }
                    }
                }
            }
            pos += 1;
        }

        // Leftovers are only possible if `items` lists a key twice.
        for i in (pos..store.n_items()).rev() {
            if !self.exiting(i) {
                store.remove(i);
            }
        }

        // A new row that's off screen (scrolled away) shouldn't slide in later
        // when it's scrolled to.
        if !entered.is_empty() {
            glib::timeout_add_local_once(self.duration(), move || {
                for object in entered {
                    object.borrow::<Row<T>>().entering.set(false);
                }
            });
        }
    }

    fn start_exit(&self, object: &glib::BoxedAnyObject, revealer: &gtk::Revealer) {
        object.borrow::<Row<T>>().exiting.set(true);
        revealer.add_css_class("hidden");
        revealer.set_reveal_child(false);

        let store = self.store.clone();
        let object = object.clone();
        glib::timeout_add_local_once(self.duration(), move || {
            if let Some(i) = store.find(&object) {
                store.remove(i);
            }
        });
    }

    fn duration(&self) -> Duration {
        Duration::from_millis(self.duration_ms as u64)
    }
}

fn new_row<T: Clone + 'static>(item: &T, entering: bool) -> glib::BoxedAnyObject {
    glib::BoxedAnyObject::new(Row {
        item: item.clone(),
        entering: Cell::new(entering),
        exiting: Cell::new(false),
        revealer: RefCell::new(None),
    })
}

fn build_factory<T: 'static>(
    rows: &RowControllers,
    create: CreateRow<T>,
    row_spacing: i32,
    duration_ms: u32,
) -> gtk::SignalListItemFactory {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        // Rows are just containers; the buttons inside them stay focusable.
        item.set_activatable(false);
        item.set_selectable(false);
        item.set_focusable(false);

        let revealer = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideDown)
            .transition_duration(duration_ms)
            .reveal_child(true)
            .build();
        revealer.add_css_class("animated-list-row");
        item.set_child(Some(&revealer));
    });

    let bind_rows = rows.clone();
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
        let row = object.borrow::<Row<T>>();

        let controller = create(&row.item);
        let content = controller.root_widget();
        content.set_margin_top(row_spacing);
        revealer.set_child(Some(&content));
        row.revealer.replace(Some(revealer.downgrade()));

        if row.exiting.get() {
            show_now(&revealer, false, duration_ms);
        } else if row.entering.replace(false) {
            show_now(&revealer, false, duration_ms);
            // Start on the next idle so the collapsed state is laid out first.
            glib::idle_add_local_once(move || {
                // The row may have been recycled for another item meanwhile.
                if revealer.child().as_ref() == Some(&content) {
                    revealer.remove_css_class("hidden");
                    revealer.set_reveal_child(true);
                }
            });
        } else {
            show_now(&revealer, true, duration_ms);
        }

        bind_rows.borrow_mut().insert(item.clone(), controller);
    });

    let unbind_rows = rows.clone();
    factory.connect_unbind(move |_, item| release_row::<T>(&unbind_rows, item));

    let teardown_rows = rows.clone();
    factory.connect_teardown(move |_, item| release_row::<T>(&teardown_rows, item));

    factory
}

/// Shows or hides a (possibly recycled) row's revealer without animating.
fn show_now(revealer: &gtk::Revealer, shown: bool, duration_ms: u32) {
    revealer.set_transition_duration(0);
    revealer.set_reveal_child(shown);
    revealer.set_transition_duration(duration_ms);
    if shown {
        revealer.remove_css_class("hidden");
    } else {
        revealer.add_css_class("hidden");
    }
}

fn release_row<T: 'static>(rows: &RowControllers, item: &glib::Object) {
    let Some(item) = item.downcast_ref::<gtk::ListItem>() else {
        return;
    };
    if let Some(object) = item.item().and_downcast::<glib::BoxedAnyObject>() {
        object.borrow::<Row<T>>().revealer.replace(None);
    }
    if let Some(revealer) = item.child().and_downcast::<gtk::Revealer>() {
        revealer.set_child(gtk::Widget::NONE);
    }
    rows.borrow_mut().remove(item);
}
