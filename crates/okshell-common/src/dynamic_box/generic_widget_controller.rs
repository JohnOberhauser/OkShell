use relm4::{
    Component, ComponentController, Controller,
    gtk::{self, prelude::*},
};
use std::any::Any;

pub trait GenericWidgetController {
    fn root_widget(&self) -> gtk::Widget;
    fn as_any(&self) -> &dyn Any;

    /// The part of the widget that starts a drag-to-reorder. `None` means all of it.
    fn drag_handle(&self) -> Option<gtk::Widget> {
        None
    }
}

impl<T> GenericWidgetController for Controller<T>
where
    T: Component + 'static,
    T::Root: IsA<gtk::Widget>,
{
    fn root_widget(&self) -> gtk::Widget {
        self.widget().clone().upcast::<gtk::Widget>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub trait GenericWidgetControllerExtSafe {
    fn downcast_ref<T: 'static>(&self) -> Option<&T>;
}

impl GenericWidgetControllerExtSafe for dyn GenericWidgetController {
    fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.as_any().downcast_ref::<T>()
    }
}
