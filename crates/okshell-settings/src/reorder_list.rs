//! An ordered list of values whose rows can be dragged into a new order.

use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel, DynamicBoxOutput,
};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_i18n::t;
use relm4::gtk::glib::object::{Cast, IsA};
use relm4::gtk::prelude::WidgetExt;
use relm4::{Component, ComponentController, Controller, Sender, gtk};
use std::any::Any;
use std::fmt::{Debug, Formatter};

/// Identifies a row for as long as it exists, wherever it moves. The same widget can
/// be in a list twice, so values can't identify rows themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RowId(u64);

/// The values and their ids, in order.
#[derive(Debug)]
struct Rows<T> {
    rows: Vec<(RowId, T)>,
    next_id: u64,
}

impl<T> Rows<T> {
    fn new(values: Vec<T>) -> Self {
        let mut rows = Self {
            rows: Vec::new(),
            next_id: 0,
        };
        rows.replace(values);
        rows
    }

    fn position(&self, id: RowId) -> Option<usize> {
        self.rows.iter().position(|(row_id, _)| *row_id == id)
    }

    fn push(&mut self, value: T) {
        self.rows.push((RowId(self.next_id), value));
        self.next_id += 1;
    }

    fn replace(&mut self, values: Vec<T>) {
        self.rows.clear();
        for value in values {
            self.push(value);
        }
    }

    /// Returns whether anything moved. Rows missing from `order` go last.
    fn apply_order(&mut self, order: &[RowId]) -> bool {
        let before: Vec<RowId> = self.rows.iter().map(|(id, _)| *id).collect();
        self.rows
            .sort_by_key(|(id, _)| order.iter().position(|o| o == id).unwrap_or(usize::MAX));
        !self.rows.iter().map(|(id, _)| id).eq(before.iter())
    }
}

pub struct ReorderList<T: 'static> {
    rows: Rows<T>,
    view: Controller<DynamicBoxModel<(RowId, T), RowId>>,
}

impl<T: Debug> Debug for ReorderList<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ReorderList").field(&self.rows).finish()
    }
}

impl<T: Clone + 'static> ReorderList<T> {
    /// `on_reorder` turns the new order after a drag into a message for `sender`; pass
    /// that order to [`Self::apply_order`].
    pub fn new<M: Debug + 'static>(
        values: Vec<T>,
        create_row: impl Fn(RowId, &T) -> Box<dyn GenericWidgetController> + 'static,
        sender: &Sender<M>,
        on_reorder: fn(Vec<RowId>) -> M,
    ) -> Self {
        let view = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory: DynamicBoxFactory {
                    id: Box::new(|(id, _): &(RowId, T)| *id),
                    create: Box::new(move |(id, value)| create_row(*id, value)),
                    update: None,
                },
                orientation: gtk::Orientation::Vertical,
                spacing: 0,
                transition_type: gtk::RevealerTransitionType::None,
                transition_duration_ms: 0,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: true,
            })
            .forward(sender, move |output| match output {
                DynamicBoxOutput::Reordered(order) => on_reorder(order),
            });
        let list = Self {
            rows: Rows::new(values),
            view,
        };
        list.sync_view();
        list
    }

    pub fn widget(&self) -> &gtk::Overlay {
        self.view.widget()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.rows.rows.iter().map(|(_, value)| value)
    }

    pub fn get(&self, id: RowId) -> Option<&T> {
        self.rows.position(id).map(|index| &self.rows.rows[index].1)
    }

    /// Changes a value without rebuilding its row.
    pub fn set(&mut self, id: RowId, value: T) {
        if let Some(index) = self.rows.position(id) {
            self.rows.rows[index].1 = value;
        }
    }

    pub fn push(&mut self, value: T) {
        self.rows.push(value);
        self.sync_view();
    }

    pub fn remove(&mut self, id: RowId) {
        self.rows.rows.retain(|(row_id, _)| *row_id != id);
        self.sync_view();
    }

    /// Replaces every row, so ids from before no longer match anything.
    pub fn replace(&mut self, values: Vec<T>) {
        self.rows.replace(values);
        self.sync_view();
    }

    /// Returns whether anything moved.
    pub fn apply_order(&mut self, order: &[RowId]) -> bool {
        let moved = self.rows.apply_order(order);
        // The view already shows this order, unless the list changed during the drag.
        self.sync_view();
        moved
    }

    fn sync_view(&self) {
        self.view
            .emit(DynamicBoxInput::SetItems(self.rows.rows.clone()));
    }
}

/// A row that is dragged by its handle, leaving its buttons and text fields usable.
pub struct DraggableRow<C: Component> {
    controller: Controller<C>,
    handle: gtk::Widget,
}

impl<C: Component> DraggableRow<C> {
    pub fn new(controller: Controller<C>, handle: impl IsA<gtk::Widget>) -> Self {
        Self {
            controller,
            handle: handle.upcast(),
        }
    }
}

impl<C> GenericWidgetController for DraggableRow<C>
where
    C: Component,
    C::Root: IsA<gtk::Widget>,
{
    fn root_widget(&self) -> gtk::Widget {
        self.controller.widget().clone().upcast()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn drag_handle(&self) -> Option<gtk::Widget> {
        Some(self.handle.clone())
    }
}

/// The six dots at the start of a row.
pub fn drag_handle() -> gtk::Image {
    let handle = gtk::Image::from_icon_name("drag-symbolic");
    handle.add_css_class("settings-drag-handle");
    handle.set_tooltip_text(Some(&t!("common-drag-to-reorder")));
    handle.set_valign(gtk::Align::Center);
    handle.set_cursor_from_name(Some("grab"));
    handle
}

#[cfg(test)]
mod tests {
    use super::{RowId, Rows};

    fn values(rows: &Rows<&'static str>) -> Vec<&'static str> {
        rows.rows.iter().map(|(_, value)| *value).collect()
    }

    #[test]
    fn applies_a_dragged_order_with_duplicate_values() {
        let mut rows = Rows::new(vec!["spacer", "clock", "spacer", "tray"]);
        assert!(rows.apply_order(&[RowId(3), RowId(0), RowId(1), RowId(2)]));
        assert_eq!(values(&rows), ["tray", "spacer", "clock", "spacer"]);
        assert!(!rows.apply_order(&[RowId(3), RowId(0), RowId(1), RowId(2)]));
    }

    #[test]
    fn ignores_an_order_from_before_the_rows_were_replaced() {
        let mut rows = Rows::new(vec!["a", "b"]);
        rows.replace(vec!["c", "d"]);
        assert!(!rows.apply_order(&[RowId(1), RowId(0)]));
        assert_eq!(values(&rows), ["c", "d"]);
    }
}
