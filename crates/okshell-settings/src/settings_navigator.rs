//! Drill-down navigation for settings pages.
//!
//! Every page gets the full clamped width. Nested settings (a widget's config,
//! widgets inside a menu widget, ...) are pushed as new pages with a back
//! button instead of being nested inline.
//!
//! Besides the back button, Escape, Alt+Left and the mouse's back button go
//! back one page.

use crate::settings_clamp::SettingsClamp;
use okshell_i18n::t;
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, Controller};
use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::{Rc, Weak};

const PAGE_MAXIMUM_WIDTH: i32 = 720;

/// GDK button number of the "back" side button on most mice.
const MOUSE_BACK_BUTTON: u32 = 8;

/// Identifies a pushed page so its owner can close it later.
pub type PageId = u64;

struct Page {
    id: PageId,
    widget: gtk::Widget,
    /// Keeps whatever drives the page (e.g. a relm4 `Controller`) alive
    /// until the page is popped.
    _keepalive: Option<Box<dyn Any>>,
}

struct Inner {
    stack: gtk::Stack,
    pages: Vec<Page>,
    /// Popped pages stay in the stack until the slide-out animation ends.
    pending_removal: Vec<Page>,
    next_id: PageId,
}

/// Cheap to clone; all clones drive the same stack.
#[derive(Clone)]
pub struct SettingsNavigator {
    inner: Rc<RefCell<Inner>>,
}

impl fmt::Debug for SettingsNavigator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let depth = self.inner.try_borrow().map(|i| i.pages.len()).ok();
        f.debug_struct("SettingsNavigator")
            .field("depth", &depth)
            .finish()
    }
}

impl Default for SettingsNavigator {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsNavigator {
    pub fn new() -> Self {
        let stack = gtk::Stack::new();
        stack.set_transition_type(gtk::StackTransitionType::SlideLeftRight);
        stack.set_hexpand(true);
        stack.set_vexpand(true);

        let inner = Rc::new(RefCell::new(Inner {
            stack: stack.clone(),
            pages: Vec::new(),
            pending_removal: Vec::new(),
            next_id: 0,
        }));

        let weak = Rc::downgrade(&inner);
        stack.connect_transition_running_notify(move |stack| {
            if !stack.is_transition_running() {
                if let Some(inner) = weak.upgrade() {
                    flush_pending(&inner);
                }
            }
        });

        let navigator = Self { inner };
        navigator.install_back_shortcuts(&stack);
        navigator
    }

    /// Escape / Alt+Left on the keyboard and the mouse's back button go back
    /// one page. They do nothing on the root page, so Escape still reaches
    /// whatever else might want it there.
    fn install_back_shortcuts(&self, stack: &gtk::Stack) {
        let weak = Rc::downgrade(&self.inner);
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            let is_back = key == gtk::gdk::Key::Escape
                || (key == gtk::gdk::Key::Left
                    && modifiers.contains(gtk::gdk::ModifierType::ALT_MASK));
            match weak.upgrade() {
                Some(inner) if is_back => {
                    if (SettingsNavigator { inner }).pop() {
                        gtk::glib::Propagation::Stop
                    } else {
                        gtk::glib::Propagation::Proceed
                    }
                }
                _ => gtk::glib::Propagation::Proceed,
            }
        });
        stack.add_controller(keys);

        let weak = Rc::downgrade(&self.inner);
        let mouse_back = gtk::GestureClick::new();
        mouse_back.set_button(MOUSE_BACK_BUTTON);
        mouse_back.connect_pressed(move |gesture, _, _, _| {
            if let Some(inner) = weak.upgrade()
                && (SettingsNavigator { inner }).pop()
            {
                gesture.set_state(gtk::EventSequenceState::Claimed);
            }
        });
        stack.add_controller(mouse_back);
    }

    /// The widget to put in your layout.
    pub fn widget(&self) -> gtk::Stack {
        self.inner.borrow().stack.clone()
    }

    /// Sets the first page. It gets the page `title` but no back button.
    pub fn push_root(&self, title: &str, content: &impl IsA<gtk::Widget>) -> PageId {
        self.push_page(
            Header::Root(title),
            content.upcast_ref::<gtk::Widget>(),
            None,
        )
    }

    /// Pushes a page with a back button, `title`, and an optional dim
    /// `subtitle` (e.g. where this page was opened from).
    pub fn push(
        &self,
        title: &str,
        subtitle: Option<&str>,
        content: &impl IsA<gtk::Widget>,
        keepalive: Option<Box<dyn Any>>,
    ) -> PageId {
        self.push_page(
            Header::Child { title, subtitle },
            content.upcast_ref::<gtk::Widget>(),
            keepalive,
        )
    }

    /// Pushes a relm4 component as a page. The page owns the controller, so the
    /// component lives exactly as long as the page is open.
    pub fn push_controller<C>(
        &self,
        title: &str,
        subtitle: Option<&str>,
        controller: Controller<C>,
    ) -> PageId
    where
        C: Component,
        C::Root: IsA<gtk::Widget>,
    {
        let widget = controller.widget().clone();
        self.push(title, subtitle, &widget, Some(Box::new(controller)))
    }

    /// Goes back one page. The root page is never popped. Returns whether a
    /// page was popped.
    pub fn pop(&self) -> bool {
        let inner = self.inner.borrow_mut();
        if inner.pages.len() <= 1 {
            return false;
        }
        let top = inner.pages.len() - 1;
        self.close_from(inner, top);
        true
    }

    /// Goes back to the first page, closing everything on top of it.
    pub fn pop_to_root(&self) {
        let inner = self.inner.borrow_mut();
        if inner.pages.len() <= 1 {
            return;
        }
        self.close_from(inner, 1);
    }

    /// Closes the page `id` and everything pushed on top of it.
    /// Does nothing if that page is no longer open.
    pub fn close(&self, id: PageId) {
        let inner = self.inner.borrow_mut();
        let Some(pos) = inner.pages.iter().position(|p| p.id == id) else {
            return;
        };
        if pos == 0 {
            return;
        }
        self.close_from(inner, pos);
    }

    fn close_from(&self, mut inner: std::cell::RefMut<'_, Inner>, pos: usize) {
        let removed: Vec<Page> = inner.pages.drain(pos..).collect();
        inner.pending_removal.extend(removed);
        let stack = inner.stack.clone();
        let visible = inner.pages.last().map(|p| p.widget.clone());
        drop(inner);

        if let Some(visible) = visible {
            stack.set_visible_child(&visible);
        }
        // With animations disabled there's no transition to wait for.
        if !stack.is_transition_running() {
            flush_pending(&self.inner);
        }
    }

    fn push_page(
        &self,
        header: Header<'_>,
        content: &gtk::Widget,
        keepalive: Option<Box<dyn Any>>,
    ) -> PageId {
        let page_box = gtk::Box::new(gtk::Orientation::Vertical, 24);
        page_box.add_css_class("settings-page");
        page_box.append(&self.build_header(header));
        page_box.append(content);

        let clamp = SettingsClamp::new(PAGE_MAXIMUM_WIDTH);
        clamp.set_hexpand(true);
        clamp.set_child(Some(&page_box));

        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_vscrollbar_policy(gtk::PolicyType::Automatic);
        scrolled.set_hscrollbar_policy(gtk::PolicyType::Never);
        scrolled.set_propagate_natural_height(false);
        scrolled.set_propagate_natural_width(false);
        scrolled.set_hexpand(true);
        scrolled.set_vexpand(true);
        scrolled.set_child(Some(&clamp));
        // Don't jump around when a control inside takes focus.
        if let Some(viewport) = scrolled.child().and_downcast::<gtk::Viewport>() {
            viewport.set_scroll_to_focus(false);
        }

        let widget: gtk::Widget = scrolled.upcast();

        let mut inner = self.inner.borrow_mut();
        let id = inner.next_id;
        inner.next_id += 1;
        inner.stack.add_child(&widget);
        inner.pages.push(Page {
            id,
            widget: widget.clone(),
            _keepalive: keepalive,
        });
        let stack = inner.stack.clone();
        drop(inner);

        stack.set_visible_child(&widget);
        id
    }

    fn build_header(&self, header: Header<'_>) -> gtk::Box {
        let (title, subtitle) = match header {
            Header::Root(title) => (title, None),
            Header::Child { title, subtitle } => (title, subtitle),
        };

        let header_box = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        header_box.add_css_class("settings-nav-header");

        if matches!(header, Header::Child { .. }) {
            let back = gtk::Button::from_icon_name("menu-left-symbolic");
            back.add_css_class("ok-button-surface");
            back.set_valign(gtk::Align::Center);
            back.set_tooltip_text(Some(&t!("common-back")));
            let weak: Weak<RefCell<Inner>> = Rc::downgrade(&self.inner);
            back.connect_clicked(move |_| {
                if let Some(inner) = weak.upgrade() {
                    SettingsNavigator { inner }.pop();
                }
            });
            header_box.append(&back);
        }

        let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
        text.set_valign(gtk::Align::Center);

        let title_label = gtk::Label::new(Some(title));
        title_label.set_css_classes(&["label-xl-bold", "settings-page-title"]);
        title_label.set_halign(gtk::Align::Start);
        text.append(&title_label);

        if let Some(subtitle) = subtitle {
            let subtitle_label = gtk::Label::new(Some(subtitle));
            subtitle_label.set_css_classes(&["label-small", "settings-row-subtitle"]);
            subtitle_label.set_halign(gtk::Align::Start);
            text.append(&subtitle_label);
        }

        header_box.append(&text);
        header_box
    }
}

#[derive(Clone, Copy)]
enum Header<'a> {
    /// Title only.
    Root(&'a str),
    /// Back button, title and an optional subtitle.
    Child {
        title: &'a str,
        subtitle: Option<&'a str>,
    },
}

fn flush_pending(inner: &Rc<RefCell<Inner>>) {
    let (stack, removed) = {
        let mut inner = inner.borrow_mut();
        (
            inner.stack.clone(),
            std::mem::take(&mut inner.pending_removal),
        )
    };
    // Borrow released: dropping a page's keepalive may run arbitrary code.
    for page in removed {
        stack.remove(&page.widget);
    }
}
