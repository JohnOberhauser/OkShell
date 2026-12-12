use crate::dynamic_box::generic_widget_controller::GenericWidgetController;
use gtk::prelude::*;
use relm4::gtk::{gdk, glib};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::cell::RefCell;
use std::rc::Rc;
use std::{
    collections::{HashMap, HashSet},
    fmt::{Debug, Formatter},
    hash::Hash,
    marker::PhantomData,
    time::Duration,
};
// ---- DynamicBox -------------------------------------------------------------

/// Duration of the "make room" animation while dragging to reorder.
const REORDER_ANIMATION_MS: u32 = 180;

/// Entry stored per key: a Revealer inserted into the box, and the child controller.
pub struct Entry {
    pub revealer: gtk::Revealer,
    pub controller: Box<dyn GenericWidgetController>,
}

/// How to build/update children.
pub struct DynamicBoxFactory<Item, Key> {
    /// Compute stable key for item.
    pub id: Box<dyn Fn(&Item) -> Key + 'static>,
    /// Create a new child controller for this item.
    pub create: Box<dyn Fn(&Item) -> Box<dyn GenericWidgetController> + 'static>,
    /// Optional: update an existing child when the item changes.
    pub update: Option<Box<dyn Fn(&Box<dyn GenericWidgetController>, &Item) + 'static>>,
}

/// Input messages to drive reconciliation.
pub enum DynamicBoxInput<Item, Key> {
    SetItems(Vec<Item>),
    FinalizeRemoval(Key),
    Reorder {
        from: Key,
        to: Key,
    },
    /// Drag-to-reorder lifecycle (sent internally by the drag source / drop target).
    DragBegin(Key),
    DragMotion {
        x: f64,
        y: f64,
    },
    DragDrop,
    DragEnd,
}

impl<Item, Key> Debug for DynamicBoxInput<Item, Key> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SetItems(items) => f.debug_tuple("SetItems").field(&items.len()).finish(),
            Self::FinalizeRemoval(_) => write!(f, "FinalizeRemoval(..)"),
            Self::Reorder { .. } => write!(f, "Reorder(..)"),
            Self::DragBegin(_) => write!(f, "DragBegin(..)"),
            Self::DragMotion { x, y } => write!(f, "DragMotion({x}, {y})"),
            Self::DragDrop => write!(f, "DragDrop"),
            Self::DragEnd => write!(f, "DragEnd"),
        }
    }
}

struct ExitAnchor<Key> {
    prev: Option<Key>, // nearest still-present key before it
    next: Option<Key>, // nearest still-present key after it
}

/// State for an in-progress drag-to-reorder.
struct DragState<Key> {
    key: Key,
    /// Insertion index among the non-dragged items.
    gap_index: usize,
    gaps: Rc<RefCell<GapAnimation>>,
}

/// Placeholder gaps, animated by hand rather than with revealers so that their total
/// size is always exactly one item (independent rounding in revealers causes 1px jitter).
struct GapAnimation {
    horizontal: bool,
    /// Main-axis size of the dragged item, including its spacing.
    size: i32,
    /// Cross-axis size of the dragged item.
    cross: i32,
    /// Gap where the item would land. It gets whatever size the collapsing gaps don't use.
    current: gtk::Box,
    collapsing: Vec<CollapsingGap>,
    tick: Option<gtk::TickCallbackId>,
}

struct CollapsingGap {
    widget: gtk::Box,
    from: i32,
    /// Frame time (µs) the collapse started; set on the first tick.
    start_us: Option<i64>,
}

impl GapAnimation {
    /// Advance one frame. Returns `true` while gaps are still animating.
    fn step(&mut self, root: &gtk::Box, now_us: i64) -> bool {
        let duration_us = REORDER_ANIMATION_MS as f64 * 1000.0;
        let (horizontal, cross) = (self.horizontal, self.cross);
        let mut used = 0;

        self.collapsing.retain_mut(|gap| {
            let start = *gap.start_us.get_or_insert(now_us);
            let t = ((now_us - start) as f64 / duration_us).clamp(0.0, 1.0);
            if t >= 1.0 {
                if gap.widget.parent().is_some() {
                    root.remove(&gap.widget);
                }
                return false;
            }
            let eased = 1.0 - (1.0 - t).powi(3); // ease-out cubic
            let size = (gap.from as f64 * (1.0 - eased)).round() as i32;
            set_gap_size(&gap.widget, horizontal, cross, size);
            used += size;
            true
        });

        set_gap_size(&self.current, horizontal, cross, (self.size - used).max(0));
        !self.collapsing.is_empty()
    }

    fn remove_all(&mut self, root: &gtk::Box) {
        if let Some(id) = self.tick.take() {
            id.remove();
        }
        let gaps = std::iter::once(&self.current).chain(self.collapsing.iter().map(|g| &g.widget));
        for gap in gaps {
            if gap.parent().is_some() {
                root.remove(gap);
            }
        }
        self.collapsing.clear();
    }
}

fn new_gap_widget() -> gtk::Box {
    let gap = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    gap.set_can_target(false);
    gap.add_css_class("dynamic_box_gap");
    gap
}

fn set_gap_size(gap: &gtk::Box, horizontal: bool, cross: i32, size: i32) {
    if horizontal {
        gap.set_size_request(size, cross);
    } else {
        gap.set_size_request(cross, size);
    }
}

fn gap_main_size(gap: &gtk::Box, horizontal: bool) -> i32 {
    if horizontal {
        gap.width_request()
    } else {
        gap.height_request()
    }
}

/// Runs the gap animation on the box's frame clock until it settles.
fn ensure_ticking(gaps: &Rc<RefCell<GapAnimation>>, root: &gtk::Box) {
    if gaps.borrow().tick.is_some() {
        return;
    }
    let anim = gaps.clone();
    let id = root.add_tick_callback(move |root, clock| {
        let mut anim = anim.borrow_mut();
        if anim.step(root, clock.frame_time()) {
            glib::ControlFlow::Continue
        } else {
            anim.tick = None;
            glib::ControlFlow::Break
        }
    });
    gaps.borrow_mut().tick = Some(id);
}

/// Init parameters.
pub struct DynamicBoxInit<Item, Key> {
    pub factory: DynamicBoxFactory<Item, Key>,
    pub orientation: gtk::Orientation,
    pub spacing: i32,

    pub transition_type: gtk::RevealerTransitionType,
    pub transition_duration_ms: u32,

    /// If true, reverse the order of the provided list.
    pub reverse: bool,
    pub retain_entries: bool,
    pub allow_drag_and_drop: bool,
}

/// A keyed container that:
/// - keeps matching-id children
/// - reorders to match new list
/// - animates removal with GtkRevealer and delays final unmount
/// - optionally supports animated drag-to-reorder
pub struct DynamicBoxModel<Item, Key>
where
    Key: Eq + Hash + Clone + 'static,
    Item: 'static,
{
    factory: DynamicBoxFactory<Item, Key>,

    orientation: gtk::Orientation,
    spacing: i32,
    transition_type: gtk::RevealerTransitionType,
    transition_duration_ms: u32,
    reverse: bool,

    pub entries: HashMap<Key, Entry>,
    exiting: HashSet<Key>,

    // Used to send FinalizeRemoval(Key) back into the component from a GLib timeout.
    finalize_tx: relm4::Sender<DynamicBoxInput<Item, Key>>,

    _phantom: PhantomData<Item>,

    pub order: Vec<Key>, // current visual order (includes exiting)
    exit_anchors: HashMap<Key, ExitAnchor<Key>>,
    retain_entries: bool,
    hidden: HashSet<Key>,
    allow_drag_and_drop: bool,
    drag_key: Rc<RefCell<Option<Key>>>,
    drag: Option<DragState<Key>>,
    /// Items received while dragging; applied once the drag ends.
    pending_items: Option<Vec<Item>>,
}

#[derive(Debug)]
pub enum DynamicBoxOutput<Key> {
    Reordered(Vec<Key>),
}

#[relm4::component(pub)]
impl<Item, Key> Component for DynamicBoxModel<Item, Key>
where
    Key: Eq + Hash + Clone + Debug + 'static,
    Item: 'static,
{
    type CommandOutput = ();
    type Init = DynamicBoxInit<Item, Key>;
    type Input = DynamicBoxInput<Item, Key>;
    type Output = DynamicBoxOutput<Key>;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "dynamic-box",
            set_orientation: model.orientation,
            // With drag-and-drop, spacing lives inside each revealer (see `with_spacing`)
            // so it animates with the item and gaps instead of popping in and out.
            set_spacing: if model.allow_drag_and_drop { 0 } else { model.spacing },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = DynamicBoxModel {
            factory: init.factory,
            orientation: init.orientation,
            spacing: init.spacing,
            transition_type: init.transition_type,
            transition_duration_ms: init.transition_duration_ms,
            reverse: init.reverse,
            entries: HashMap::new(),
            exiting: HashSet::new(),
            finalize_tx: sender.input_sender().clone(),
            _phantom: PhantomData,
            order: Vec::new(),
            exit_anchors: HashMap::new(),
            retain_entries: init.retain_entries,
            hidden: HashSet::new(),
            allow_drag_and_drop: init.allow_drag_and_drop,
            drag_key: Rc::new(RefCell::new(None)),
            drag: None,
            pending_items: None,
        };

        let widgets = view_output!();

        if model.allow_drag_and_drop {
            model.attach_drop_target(&root);
        }

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match message {
            DynamicBoxInput::SetItems(mut items) => {
                if self.reverse {
                    items.reverse();
                }
                // Don't shuffle children underneath an active drag; apply afterwards.
                if self.drag.is_some() {
                    self.pending_items = Some(items);
                    return;
                }
                self.reconcile(root, items);
            }
            DynamicBoxInput::FinalizeRemoval(key) => {
                self.finalize_removal(root, key);
            }
            DynamicBoxInput::Reorder { from, to } => {
                if from == to {
                    return;
                }
                let Some(from_idx) = self.order.iter().position(|k| *k == from) else {
                    return;
                };
                let Some(to_idx_before_remove) = self.order.iter().position(|k| *k == to) else {
                    return;
                };
                let moving_forward = from_idx < to_idx_before_remove;

                self.order.remove(from_idx);

                let to_idx = self
                    .order
                    .iter()
                    .position(|k| *k == to)
                    .unwrap_or(self.order.len());
                let insert_idx = if moving_forward { to_idx + 1 } else { to_idx };
                self.order.insert(insert_idx, from.clone());

                self.sync_children(root);
                let _ = sender.output(DynamicBoxOutput::Reordered(self.order.clone()));
            }
            DynamicBoxInput::DragBegin(key) => {
                self.begin_drag(root, key);
            }
            DynamicBoxInput::DragMotion { x, y } => {
                self.drag_motion(root, x, y);
            }
            DynamicBoxInput::DragDrop => {
                if let Some(order) = self.finish_drag(root, true) {
                    let _ = sender.output(DynamicBoxOutput::Reordered(order));
                }
            }
            DynamicBoxInput::DragEnd => {
                // No-op after a successful drop; restores the item if the drag was cancelled.
                self.finish_drag(root, false);
            }
        }
    }
}

impl<Item, Key> DynamicBoxModel<Item, Key>
where
    Key: Eq + Hash + Clone + 'static,
    Item: 'static,
{
    pub fn reconcile(&mut self, root: &gtk::Box, items: Vec<Item>) {
        // 1) Compute desired order and set.
        let mut desired: Vec<(Key, Item)> = Vec::with_capacity(items.len());
        for item in items {
            desired.push(((self.factory.id)(&item), item));
        }

        let desired_keys: Vec<Key> = desired.iter().map(|(k, _)| k.clone()).collect();

        let mut desired_set: HashSet<Key> = HashSet::with_capacity(desired.len());
        for (k, _) in desired.iter() {
            desired_set.insert(k.clone());
        }

        // 2) Ensure all desired entries exist (create new if missing) and update existing.
        for (key, item) in desired.iter() {
            if let Some(entry) = self.entries.get_mut(key) {
                // Cancel exit if it was exiting.
                if self.exiting.remove(key) {
                    self.hidden.remove(key);
                    self.exit_anchors.remove(key);
                    entry.revealer.set_visible(true);
                    entry.revealer.set_reveal_child(true);
                    entry.revealer.add_css_class("visible");
                } else if self.hidden.remove(key) {
                    // Was fully hidden (retained), bring it back
                    entry.revealer.set_visible(true);
                    entry.revealer.set_reveal_child(true);
                    entry.revealer.add_css_class("visible");
                    if !self.order.iter().any(|k| k == key) {
                        self.order.push(key.clone());
                    }
                }

                if let Some(update) = &self.factory.update {
                    update(&entry.controller, item);
                }
            } else {
                let controller = (self.factory.create)(item);
                let child_widget = controller.root_widget();

                let revealer = gtk::Revealer::new();
                revealer.set_transition_type(self.transition_type);
                revealer.set_transition_duration(self.transition_duration_ms);
                revealer.set_reveal_child(false);
                revealer.add_css_class("dynamic_box_revealer");

                if self.allow_drag_and_drop {
                    revealer.set_child(Some(&self.with_spacing(&child_widget)));
                    self.attach_drag_source(&child_widget, key);
                } else {
                    revealer.set_child(Some(&child_widget));
                }

                root.append(&revealer);

                // Enter: instant if duration is 0, otherwise animate on next idle.
                if self.transition_duration_ms == 0 {
                    revealer.set_reveal_child(true);
                    revealer.add_css_class("visible");
                } else {
                    let revealer_clone = revealer.clone();
                    glib::idle_add_local_once(move || {
                        revealer_clone.set_reveal_child(true);
                        revealer_clone.add_css_class("visible");
                    });
                }

                self.entries.insert(
                    key.clone(),
                    Entry {
                        revealer,
                        controller,
                    },
                );

                // If this key is brand new, ensure it's in order (we rebuild order below anyway,
                // but this helps anchor correctness if something exits in same reconcile).
                if !self.order.iter().any(|k| k == key) {
                    self.order.push(key.clone());
                }
            }
        }

        // 3) Start exit animation for missing keys: record anchors first, then animate out.
        let missing_keys: Vec<Key> = self
            .entries
            .keys()
            .filter(|k| !desired_set.contains(*k) && !self.hidden.contains(*k))
            .cloned()
            .collect();

        for key in missing_keys {
            if self.exiting.contains(&key) {
                continue;
            }

            // Record anchor so it stays positioned while desired changes.
            self.record_exit_anchor(&key, &desired_set);

            if let Some(entry) = self.entries.get(&key) {
                self.exiting.insert(key.clone());

                if self.transition_duration_ms == 0 {
                    // Skip animation entirely — finalize immediately via zero-delay timeout.
                    let delay = Duration::from_millis(0);
                    self.schedule_finalize_removal(key, delay);
                } else {
                    entry.revealer.remove_css_class("visible");
                    entry.revealer.set_reveal_child(false);
                    let delay = Duration::from_millis(self.transition_duration_ms as u64);
                    self.schedule_finalize_removal(key, delay);
                }
            }
        }

        // 4) Rebuild visual order: desired keys in desired order, plus exiting keys inserted by anchors.
        self.rebuild_order(&desired_keys, &desired_set);

        // 5) Reorder GTK children to match `self.order` (includes exiting).
        self.sync_children(root);
    }

    /// Reorder GTK children to match `self.order`.
    fn sync_children(&self, root: &gtk::Box) {
        let mut prev: Option<gtk::Widget> = None;
        for key in self.order.iter() {
            if let Some(entry) = self.entries.get(key) {
                let w: gtk::Widget = entry.revealer.clone().upcast();
                root.reorder_child_after(&w, prev.as_ref());
                prev = Some(w);
            }
        }
    }

    fn record_exit_anchor(&mut self, key: &Key, desired_set: &HashSet<Key>) {
        // If we already have one, keep it (stable).
        if self.exit_anchors.contains_key(key) {
            return;
        }

        let Some(pos) = self.order.iter().position(|k| k == key) else {
            self.exit_anchors.insert(
                key.clone(),
                ExitAnchor {
                    prev: None,
                    next: None,
                },
            );
            return;
        };

        let prev = self.order[..pos]
            .iter()
            .rev()
            .find(|k| desired_set.contains(*k))
            .cloned();

        let next = self.order[pos + 1..]
            .iter()
            .find(|k| desired_set.contains(*k))
            .cloned();

        self.exit_anchors
            .insert(key.clone(), ExitAnchor { prev, next });
    }

    fn rebuild_order(&mut self, desired_keys: &[Key], desired_set: &HashSet<Key>) {
        // Base: desired order (allows new keys in top/middle naturally)
        let mut new_order: Vec<Key> = desired_keys.to_vec();

        // Exiting keys in current visual order (stable when multiple exits)
        let exiting_in_visual_order: Vec<Key> = self
            .order
            .iter()
            .filter(|k| self.exiting.contains(*k) && !desired_set.contains(*k))
            .cloned()
            .collect();

        for key in exiting_in_visual_order {
            if new_order.iter().any(|k| k == &key) {
                continue;
            }

            let insert_at = match self.exit_anchors.get(&key) {
                Some(a) => {
                    if let Some(prev) = &a.prev {
                        if let Some(i) = new_order.iter().position(|k| k == prev) {
                            i + 1
                        } else if let Some(next) = &a.next {
                            new_order
                                .iter()
                                .position(|k| k == next)
                                .unwrap_or(new_order.len())
                        } else {
                            new_order.len()
                        }
                    } else if let Some(next) = &a.next {
                        new_order.iter().position(|k| k == next).unwrap_or(0)
                    } else {
                        new_order.len()
                    }
                }
                None => new_order.len(),
            };

            new_order.insert(insert_at.min(new_order.len()), key);
        }

        self.order = new_order;
    }

    fn schedule_finalize_removal(&self, key: Key, delay: Duration) {
        let tx = self.finalize_tx.clone();
        glib::timeout_add_local_once(delay, move || {
            // Ignore error if component is gone.
            let _ = tx.send(DynamicBoxInput::FinalizeRemoval(key));
        });
    }

    fn finalize_removal(&mut self, root: &gtk::Box, key: Key) {
        // Only remove if it is still exiting. (It might have been re-added meanwhile.)
        if !self.exiting.remove(&key) {
            return;
        }

        self.exit_anchors.remove(&key);
        self.order.retain(|k| k != &key);

        if self.retain_entries {
            // Keep the entry alive but hide it from layout
            if let Some(entry) = self.entries.get(&key) {
                entry.revealer.set_visible(false);
                self.hidden.insert(key);
            }
        } else {
            if let Some(entry) = self.entries.remove(&key) {
                root.remove(&entry.revealer);
                entry.revealer.unparent();
            }
        }
    }

    pub fn for_each_entry(&self, mut f: impl FnMut(&Key, &Entry)) {
        for (k, e) in &self.entries {
            f(k, e);
        }
    }

    // ---- Drag to reorder ----------------------------------------------------

    /// Visible, non-exiting keys other than the one being dragged, in visual order.
    fn others(&self, drag_key: &Key) -> Vec<Key> {
        self.order
            .iter()
            .filter(|k| *k != drag_key && !self.exiting.contains(*k) && !self.hidden.contains(*k))
            .cloned()
            .collect()
    }

    /// Wraps a child so the box spacing is part of the revealer's animated size.
    /// The spacing is split evenly before and after the child.
    fn with_spacing(&self, child: &impl IsA<gtk::Widget>) -> gtk::Widget {
        let wrapper = gtk::Box::new(self.orientation, 0);
        let before = self.spacing / 2;
        let after = self.spacing - before;
        if self.orientation == gtk::Orientation::Horizontal {
            wrapper.set_margin_start(before);
            wrapper.set_margin_end(after);
        } else {
            wrapper.set_margin_top(before);
            wrapper.set_margin_bottom(after);
        }
        wrapper.append(child);
        wrapper.upcast()
    }

    fn begin_drag(&mut self, root: &gtk::Box, key: Key) {
        if self.drag.is_some() {
            return;
        }
        let Some(source) = self.entries.get(&key).map(|e| e.revealer.clone()) else {
            return;
        };

        let horizontal = self.orientation == gtk::Orientation::Horizontal;
        let (size, cross) = if horizontal {
            (source.width(), source.height())
        } else {
            (source.height(), source.width())
        };

        let others = self.others(&key);
        let gap_index = self
            .order
            .iter()
            .take_while(|k| **k != key)
            .filter(|k| others.contains(k))
            .count();

        // Swap the item for a full-size gap, so nothing moves yet.
        let current = new_gap_widget();
        set_gap_size(&current, horizontal, cross, size);
        root.insert_child_after(&current, Some(&source));
        source.set_visible(false);

        self.drag = Some(DragState {
            key,
            gap_index,
            gaps: Rc::new(RefCell::new(GapAnimation {
                horizontal,
                size,
                cross,
                current,
                collapsing: Vec::new(),
                tick: None,
            })),
        });
    }

    fn drag_motion(&mut self, root: &gtk::Box, x: f64, y: f64) {
        let Some(drag) = &self.drag else {
            return;
        };

        let horizontal = self.orientation == gtk::Orientation::Horizontal;
        let pointer = if horizontal { x } else { y };
        let others = self.others(&drag.key);

        // Insertion index = how many item midpoints the pointer has passed.
        let mut index = 0;
        for key in &others {
            let Some(bounds) = self
                .entries
                .get(key)
                .and_then(|e| e.revealer.compute_bounds(root))
            else {
                continue;
            };
            let mid = if horizontal {
                bounds.x() + bounds.width() / 2.0
            } else {
                bounds.y() + bounds.height() / 2.0
            };
            if pointer > mid as f64 {
                index += 1;
            } else {
                break;
            }
        }

        if index != drag.gap_index {
            self.move_gap(root, &others, index);
        }
    }

    /// Start collapsing the current gap and open a new one at `index`.
    fn move_gap(&mut self, root: &gtk::Box, others: &[Key], index: usize) {
        let prev: Option<gtk::Widget> = index
            .checked_sub(1)
            .and_then(|i| others.get(i))
            .and_then(|k| self.entries.get(k))
            .map(|e| e.revealer.clone().upcast());

        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        drag.gap_index = index;

        {
            let mut anim = drag.gaps.borrow_mut();
            let new_gap = new_gap_widget();
            set_gap_size(&new_gap, anim.horizontal, anim.cross, 0);
            root.insert_child_after(&new_gap, prev.as_ref());

            let old = std::mem::replace(&mut anim.current, new_gap);
            let from = gap_main_size(&old, anim.horizontal);
            anim.collapsing.push(CollapsingGap {
                widget: old,
                from,
                start_us: None,
            });
        }

        ensure_ticking(&drag.gaps, root);
    }

    /// Ends the drag. With `commit`, moves the item to the gap and returns the new order
    /// if it changed; otherwise restores the item to its original spot.
    fn finish_drag(&mut self, root: &gtk::Box, commit: bool) -> Option<Vec<Key>> {
        let drag = self.drag.take()?;
        let mut changed = None;

        if commit {
            let others = self.others(&drag.key);
            let gap_index = drag.gap_index.min(others.len());

            let mut new_order: Vec<Key> = self
                .order
                .iter()
                .filter(|k| **k != drag.key)
                .cloned()
                .collect();
            let insert_at = if gap_index == 0 {
                0
            } else {
                new_order
                    .iter()
                    .position(|k| *k == others[gap_index - 1])
                    .map_or(new_order.len(), |p| p + 1)
            };
            new_order.insert(insert_at, drag.key.clone());

            if new_order != self.order {
                self.order = new_order;
                changed = Some(self.order.clone());
            }
        }

        drag.gaps.borrow_mut().remove_all(root);

        self.sync_children(root);
        if let Some(entry) = self.entries.get(&drag.key) {
            entry.revealer.set_visible(true);
        }

        if let Some(items) = self.pending_items.take() {
            self.reconcile(root, items);
        }

        changed
    }

    fn attach_drag_source(&self, child: &gtk::Widget, key: &Key) {
        let source = gtk::DragSource::new();
        source.set_actions(gdk::DragAction::MOVE);

        let drag_key = self.drag_key.clone();
        let key_for_prepare = key.clone();
        source.connect_prepare(move |_src, _x, _y| {
            *drag_key.borrow_mut() = Some(key_for_prepare.clone());
            // We still need to return *something* — an empty string is fine,
            // the real key travels via the Rc side channel.
            Some(gdk::ContentProvider::for_value(&"".to_value()))
        });

        let tx = self.finalize_tx.clone();
        let key_for_begin = key.clone();
        source.connect_drag_begin(move |src, _drag| {
            if let Some(w) = src.widget() {
                // Static snapshot: the item is hidden while dragging, so the default
                // (live) drag icon would go blank.
                let icon = gtk::WidgetPaintable::new(Some(&w)).current_image();
                src.set_icon(Some(&icon), w.width() / 2, w.height() / 2);
            }
            let _ = tx.send(DynamicBoxInput::DragBegin(key_for_begin.clone()));
        });

        let drag_key = self.drag_key.clone();
        let tx = self.finalize_tx.clone();
        source.connect_drag_end(move |_src, _drag, _delete| {
            *drag_key.borrow_mut() = None;
            let _ = tx.send(DynamicBoxInput::DragEnd);
        });

        child.add_controller(source);
    }

    /// One drop target on the box itself, so drops land anywhere, including on gaps.
    fn attach_drop_target(&self, root: &gtk::Box) {
        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);

        let drag_key = self.drag_key.clone();
        let tx = self.finalize_tx.clone();
        target.connect_motion(move |_target, x, y| {
            // Only react to our own drags, not arbitrary text dragged in from elsewhere.
            if drag_key.borrow().is_none() {
                return gdk::DragAction::empty();
            }
            let _ = tx.send(DynamicBoxInput::DragMotion { x, y });
            gdk::DragAction::MOVE
        });

        let drag_key = self.drag_key.clone();
        let tx = self.finalize_tx.clone();
        target.connect_drop(move |_target, _value, _x, _y| {
            if drag_key.borrow().is_none() {
                return false;
            }
            let _ = tx.send(DynamicBoxInput::DragDrop);
            true
        });

        root.add_controller(target);
    }
}

// ---- Example usage -----------------------------------------------------------
//
// Suppose you have Item = MyRowData and you want a child component MyRowComp.
//
// let factory = DynamicBoxFactory::<MyRowData, u64> {
//     id: Box::new(|item| item.id),
//     create: Box::new(|item| {
//         let ctrl: Controller<MyRowComp> = MyRowComp::builder().launch(item.clone().into());
//         Box::new(ctrl) as Box<dyn GenericWidgetController>
//     }),
//     update: None, // Prefer typed updates; see note below.
// };
//
// let dynamic: Controller<DynamicBoxModel<MyRowData, u64>> =
//     DynamicBoxModel::builder().launch(DynamicBoxInit {
//         factory,
//         orientation: gtk::Orientation::Vertical,
//         spacing: 8,
//         transition_type: gtk::RevealerTransitionType::Crossfade,
//         transition_duration_ms: 220,
//         reverse: false,
//         retain_entries: false,
//         allow_drag_and_drop: false,
//     });
//
// // Later:
// dynamic.sender().send(DynamicBoxInput::SetItems(new_items)).unwrap();
