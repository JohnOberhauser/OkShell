//! A single-child container that turns its child a quarter turn, for showing
//! text along a vertical bar.
//!
//! The child is measured and allocated as if it were upright, with width and
//! height swapped, and then turned with an allocation transform. GTK applies
//! that transform to drawing, clipping and input alike, so the child behaves
//! normally: labels, scrolled windows and buttons inside need no changes.

use gtk::{glib, graphene, gsk, prelude::*, subclass::prelude::*};
use relm4::gtk;
use std::cell::{Cell, RefCell};

/// How far the child is turned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rotation {
    /// Upright; the bin is a plain wrapper.
    #[default]
    None,
    /// A quarter turn clockwise. Text reads top to bottom.
    Clockwise,
    /// A quarter turn counterclockwise. Text reads bottom to top.
    CounterClockwise,
}

impl Rotation {
    fn is_sideways(self) -> bool {
        self != Rotation::None
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct RotatedBin {
        pub(super) child: RefCell<Option<gtk::Widget>>,
        pub(super) rotation: Cell<Rotation>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RotatedBin {
        const NAME: &'static str = "OkRotatedBin";
        type Type = super::RotatedBin;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("rotatedbin");
        }
    }

    impl ObjectImpl for RotatedBin {
        fn dispose(&self) {
            if let Some(child) = self.child.take() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for RotatedBin {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            let Some(child) = self.child.borrow().clone() else {
                return gtk::SizeRequestMode::ConstantSize;
            };
            let mode = child.request_mode();
            if !self.rotation.get().is_sideways() {
                return mode;
            }
            match mode {
                gtk::SizeRequestMode::HeightForWidth => gtk::SizeRequestMode::WidthForHeight,
                gtk::SizeRequestMode::WidthForHeight => gtk::SizeRequestMode::HeightForWidth,
                other => other,
            }
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.child.borrow().clone() else {
                return (0, 0, -1, -1);
            };
            if !child.should_layout() {
                return (0, 0, -1, -1);
            }
            if !self.rotation.get().is_sideways() {
                return child.measure(orientation, for_size);
            }
            // Our width is the child's height and the other way around.
            // `for_size` is a size along the other axis, which swaps the same way.
            let child_orientation = match orientation {
                gtk::Orientation::Horizontal => gtk::Orientation::Vertical,
                _ => gtk::Orientation::Horizontal,
            };
            let (min, nat, _, _) = child.measure(child_orientation, for_size);
            // A baseline makes no sense once text is sideways.
            (min, nat, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(child) = self.child.borrow().clone() else {
                return;
            };
            if !child.should_layout() {
                return;
            }
            // The child is laid out upright at the origin, then turned about
            // the origin and moved back into our box. Transforms apply last
            // call first: rotate, then translate.
            match self.rotation.get() {
                Rotation::None => child.allocate(width, height, baseline, None),
                Rotation::Clockwise => {
                    let transform = gsk::Transform::new()
                        .translate(&graphene::Point::new(width as f32, 0.0))
                        .rotate(90.0);
                    child.allocate(height, width, -1, Some(transform));
                }
                Rotation::CounterClockwise => {
                    let transform = gsk::Transform::new()
                        .translate(&graphene::Point::new(0.0, height as f32))
                        .rotate(-90.0);
                    child.allocate(height, width, -1, Some(transform));
                }
            }
        }
    }
}

glib::wrapper! {
    pub struct RotatedBin(ObjectSubclass<imp::RotatedBin>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for RotatedBin {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl RotatedBin {
    pub fn new(rotation: Rotation) -> Self {
        let bin = Self::default();
        bin.set_rotation(rotation);
        bin
    }

    pub fn rotation(&self) -> Rotation {
        self.imp().rotation.get()
    }

    pub fn set_rotation(&self, rotation: Rotation) {
        if self.imp().rotation.replace(rotation) != rotation {
            self.queue_resize();
        }
    }

    pub fn child(&self) -> Option<gtk::Widget> {
        self.imp().child.borrow().clone()
    }

    pub fn set_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        let child = child.map(|c| c.as_ref().clone());
        if self.imp().child.borrow().as_ref() == child.as_ref() {
            return;
        }
        if let Some(old) = self.imp().child.take() {
            old.unparent();
        }
        if let Some(child) = &child {
            child.set_parent(self);
        }
        self.imp().child.replace(child);
        self.queue_resize();
    }
}
