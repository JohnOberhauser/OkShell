//! Rows built in code, for lists whose content changes at runtime.

use relm4::gtk;
use relm4::gtk::prelude::*;

pub(crate) fn clear(list: &gtk::Box) {
    while let Some(child) = list.first_child() {
        list.remove(&child);
    }
}

pub(crate) fn title_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_css_classes(&["label-medium", "settings-row-title"]);
    label.set_halign(gtk::Align::Start);
    label.set_valign(gtk::Align::Center);
    label.set_hexpand(true);
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    label
}

pub(crate) fn dim_label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_css_classes(&["label-small", "settings-row-subtitle"]);
    label
}

/// A row with only a dim text, for empty lists.
pub(crate) fn note_row(text: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&dim_label(text));
    row
}

/// A title with a value that can be copied.
pub(crate) fn detail_row(title: &str, value: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&title_label(title));

    let value = dim_label(value);
    value.set_selectable(true);
    value.set_justify(gtk::Justification::Right);
    value.set_valign(gtk::Align::Center);
    row.append(&value);
    row
}

/// A row that opens another page, with an optional dim `status` at its end.
pub(crate) fn nav_row(
    icon: &str,
    title: &str,
    status: Option<&str>,
    on_click: impl Fn() + 'static,
) -> gtk::Button {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    content.append(&gtk::Image::from_icon_name(icon));
    content.append(&title_label(title));
    if let Some(status) = status {
        content.append(&dim_label(status));
    }
    content.append(&gtk::Image::from_icon_name("menu-right-symbolic"));

    let button = gtk::Button::new();
    button.set_css_classes(&["settings-row", "settings-nav-row"]);
    button.set_child(Some(&content));
    button.connect_clicked(move |_| on_click());
    button
}

/// A title with a control at the end.
pub(crate) fn control_row(title: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    row.add_css_class("settings-row");
    row.append(&title_label(title));
    row.append(control);
    row
}
