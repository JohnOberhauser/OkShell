//! A single-child container that caps its child's width and centers it,
//! similar to `AdwClamp` but without a libadwaita dependency.

use relm4::gtk;
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::gtk::subclass::prelude::*;
use std::cell::{Cell, RefCell};

const DEFAULT_MAXIMUM_WIDTH: i32 = 720;

mod imp {
    use super::*;

    pub struct SettingsClamp {
        pub maximum_width: Cell<i32>,
        pub child: RefCell<Option<gtk::Widget>>,
    }

    impl Default for SettingsClamp {
        fn default() -> Self {
            Self {
                maximum_width: Cell::new(DEFAULT_MAXIMUM_WIDTH),
                child: RefCell::new(None),
            }
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for SettingsClamp {
        const NAME: &'static str = "OkSettingsClamp";
        type Type = super::SettingsClamp;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for SettingsClamp {
        fn dispose(&self) {
            if let Some(child) = self.child.take() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for SettingsClamp {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            // Wrapping labels inside need height-for-width.
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.child.borrow().clone() else {
                return (0, 0, -1, -1);
            };

            match orientation {
                gtk::Orientation::Horizontal => {
                    let (min, nat, _, _) = child.measure(orientation, for_size);
                    (min, nat.min(self.maximum_width.get()).max(min), -1, -1)
                }
                _ => {
                    // Height depends on the width the child will actually get.
                    let width = if for_size < 0 {
                        -1
                    } else {
                        self.clamped_width(&child, for_size)
                    };
                    child.measure(orientation, width)
                }
            }
        }

        fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
            let Some(child) = self.child.borrow().clone() else {
                return;
            };
            let child_width = self.clamped_width(&child, width);
            let x = (width - child_width) / 2;
            child.size_allocate(&gtk::Allocation::new(x, 0, child_width, height), baseline);
        }
    }

    impl SettingsClamp {
        fn clamped_width(&self, child: &gtk::Widget, available: i32) -> i32 {
            let (child_min, _, _, _) = child.measure(gtk::Orientation::Horizontal, -1);
            available.min(self.maximum_width.get()).max(child_min)
        }
    }
}

glib::wrapper! {
    pub struct SettingsClamp(ObjectSubclass<imp::SettingsClamp>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl SettingsClamp {
    pub fn new(maximum_width: i32) -> Self {
        let obj: Self = glib::Object::new();
        obj.set_maximum_width(maximum_width);
        obj
    }

    pub fn set_maximum_width(&self, maximum_width: i32) {
        self.imp().maximum_width.set(maximum_width);
        self.queue_resize();
    }

    pub fn set_child(&self, child: Option<&impl IsA<gtk::Widget>>) {
        let imp = self.imp();
        if let Some(old) = imp.child.take() {
            old.unparent();
        }
        if let Some(child) = child {
            let child = child.clone().upcast::<gtk::Widget>();
            child.set_parent(self);
            imp.child.replace(Some(child));
        }
        self.queue_resize();
    }
}

impl Default for SettingsClamp {
    fn default() -> Self {
        Self::new(DEFAULT_MAXIMUM_WIDTH)
    }
}
