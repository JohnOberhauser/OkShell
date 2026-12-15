//! Drill-down navigation for settings pages.
//!
//! Every page gets the full clamped width. Nested settings (a widget's config,
//! widgets inside a menu widget, ...) are pushed as new pages with a back
//! button instead of being nested inline.

use crate::settings_clamp::SettingsClamp;
use relm4::gtk;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, Controller};
use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::{Rc, Weak};

const PAGE_MAXIMUM_WIDTH: i32 = 720;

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

        Self { inner }
    }

    /// The widget to put in your layout.
    pub fn widget(&self) -> gtk::Stack {
        self.inner.borrow().stack.clone()
    }

    /// Sets the first page. It has no header or back button.
    pub fn push_root(&self, content: &impl IsA<gtk::Widget>) -> PageId {
        self.push_page(None, content.upcast_ref::<gtk::Widget>(), None)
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
            Some((title, subtitle)),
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

    /// Goes back one page. The root page is never popped.
    pub fn pop(&self) {
        let inner = self.inner.borrow_mut();
        if inner.pages.len() <= 1 {
            return;
        }
        let top = inner.pages.len() - 1;
        self.close_from(inner, top);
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
        header: Option<(&str, Option<&str>)>,
        content: &gtk::Widget,
        keepalive: Option<Box<dyn Any>>,
    ) -> PageId {
        let page_box = gtk::Box::new(gtk::Orientation::Vertical, 24);
        page_box.add_css_class("settings-page");
        if let Some((title, subtitle)) = header {
            page_box.append(&self.build_header(title, subtitle));
        }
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

    fn build_header(&self, title: &str, subtitle: Option<&str>) -> gtk::Box {
        let header = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        header.add_css_class("settings-nav-header");

        let back = gtk::Button::from_icon_name("menu-left-symbolic");
        back.add_css_class("ok-button-surface");
        back.set_valign(gtk::Align::Center);
        back.set_tooltip_text(Some("Back"));
        let weak: Weak<RefCell<Inner>> = Rc::downgrade(&self.inner);
        back.connect_clicked(move |_| {
            if let Some(inner) = weak.upgrade() {
                SettingsNavigator { inner }.pop();
            }
        });

        let text = gtk::Box::new(gtk::Orientation::Vertical, 0);
        text.set_valign(gtk::Align::Center);

        let title_label = gtk::Label::new(Some(title));
        title_label.add_css_class("label-large-bold");
        title_label.set_halign(gtk::Align::Start);
        text.append(&title_label);

        if let Some(subtitle) = subtitle {
            let subtitle_label = gtk::Label::new(Some(subtitle));
            subtitle_label.set_css_classes(&["label-small", "settings-row-subtitle"]);
            subtitle_label.set_halign(gtk::Align::Start);
            text.append(&subtitle_label);
        }

        header.append(&back);
        header.append(&text);
        header
    }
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
