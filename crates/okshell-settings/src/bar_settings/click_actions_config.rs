//! The config page of bar widgets with configurable mouse clicks. Built in
//! code because each widget has its own type of click action.

use crate::rows::control_row;
use okshell_config::schema::bars::{ClickAction, ClickActions, ClickConfig};
use okshell_i18n::t;
use relm4::gtk;
use relm4::gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// `on_change` gets the whole config after every edit.
pub(crate) fn click_actions_page<A: ClickAction>(
    config: &ClickActions<A>,
    on_change: impl Fn(ClickActions<A>) + 'static,
) -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.add_css_class("settings-group");

    let config = Rc::new(RefCell::new(config.clone()));
    let on_change = Rc::new(on_change);

    let buttons: [(String, fn(&mut ClickActions<A>) -> &mut ClickConfig<A>); 3] = [
        (t!("bar-click-left"), |c| &mut c.left_click),
        (t!("bar-click-middle"), |c| &mut c.middle_click),
        (t!("bar-click-right"), |c| &mut c.right_click),
    ];
    for (title, field) in buttons {
        let initial = field(&mut config.borrow_mut()).clone();
        let config = config.clone();
        let on_change = on_change.clone();
        append_click_rows(&page, &title, initial, move |click| {
            let changed = {
                let mut config = config.borrow_mut();
                let current = field(&mut config);
                if *current == click {
                    return;
                }
                *current = click;
                config.clone()
            };
            on_change(changed);
        });
    }

    page
}

/// Adds a dropdown for the action, and an entry for the command that only
/// shows while the action is to run one.
fn append_click_rows<A: ClickAction>(
    page: &gtk::Box,
    title: &str,
    initial: ClickConfig<A>,
    on_change: impl Fn(ClickConfig<A>) + 'static,
) {
    let names: gtk::StringList = A::ALL.iter().map(|a| a.display_name()).collect();
    let dropdown = gtk::DropDown::new(Some(names), gtk::Expression::NONE);
    dropdown.set_width_request(200);
    dropdown.set_valign(gtk::Align::Center);
    dropdown.set_selected(
        A::ALL
            .iter()
            .position(|a| *a == initial.action)
            .unwrap_or(0) as u32,
    );
    page.append(&control_row(title, &dropdown));

    let entry = gtk::Entry::new();
    entry.add_css_class("ok-entry-with-border");
    entry.set_width_request(300);
    entry.set_valign(gtk::Align::Center);
    entry.set_placeholder_text(Some(&t!("bar-click-command-placeholder")));
    entry.set_text(&initial.command);
    let command_row = control_row(&t!("bar-click-command"), &entry);
    command_row.set_visible(initial.action == A::RUN_COMMAND);
    page.append(&command_row);

    let selected = |dropdown: &gtk::DropDown| {
        A::ALL
            .get(dropdown.selected() as usize)
            .copied()
            .unwrap_or_default()
    };
    // Weak references, since the widgets' own handlers call this.
    let commit = {
        let dropdown = dropdown.downgrade();
        let entry = entry.downgrade();
        Rc::new(move || {
            if let (Some(dropdown), Some(entry)) = (dropdown.upgrade(), entry.upgrade()) {
                on_change(ClickConfig {
                    action: selected(&dropdown),
                    command: entry.text().trim().to_string(),
                });
            }
        })
    };

    let on_select = commit.clone();
    dropdown.connect_selected_notify(move |dropdown| {
        command_row.set_visible(selected(dropdown) == A::RUN_COMMAND);
        on_select();
    });

    // Saving rebuilds the bar's widgets, so wait until the command is
    // finished rather than saving every keystroke.
    let on_activate = commit.clone();
    entry.connect_activate(move |_| on_activate());
    let focus = gtk::EventControllerFocus::new();
    let on_leave = commit.clone();
    focus.connect_leave(move |_| on_leave());
    entry.add_controller(focus);
    // The page or window can close without the entry losing focus first.
    entry.connect_unmap(move |_| commit());
}
