//! Sizes the lists in menu widgets by their "expand vertically" and "min height" options.

use okshell_config::schema::menus::ListHeight;
use relm4::gtk;
use relm4::gtk::prelude::*;

/// Keeps an expanding list usable when the other widgets in the menu need the room.
pub(crate) const EXPANDED_MIN_HEIGHT: i32 = 160;

/// Makes `list` expand, or gives it a fixed height.
///
/// Most menus are only as tall as their content asks for, so there an expanding list has to
/// ask for the height of all its rows. It gets less, and scrolls, when the screen is full.
///
/// `expanded_min_height` is the least an expanding list shrinks to.
pub(crate) fn set_list_height(
    list: &gtk::ScrolledWindow,
    height: ListHeight,
    expanded_min_height: i32,
) {
    // Set even if it's false, or the list takes over the `vexpand` of a widget inside it.
    list.set_vexpand(height.expand_vertically);
    list.set_propagate_natural_height(height.expand_vertically);
    list.set_min_content_height(min_list_height(height, expanded_min_height));
}

/// The least height to give a list.
pub(crate) fn min_list_height(height: ListHeight, expanded_min_height: i32) -> i32 {
    if height.expand_vertically {
        expanded_min_height
    } else {
        height.min_height as i32
    }
}
