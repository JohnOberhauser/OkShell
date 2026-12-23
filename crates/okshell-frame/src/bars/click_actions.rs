use okshell_config::schema::bars::{ClickAction, ClickActions, ClickConfig};
use relm4::gtk;
use relm4::gtk::prelude::{ButtonExt, GestureSingleExt, WidgetExt};
use std::rc::Rc;

/// Calls `run` with the configured action when `button` is clicked with the
/// left, middle or right mouse button.
pub(crate) fn connect_click_actions<A: ClickAction>(
    button: &gtk::Button,
    actions: ClickActions<A>,
    run: impl Fn(&ClickConfig<A>) + 'static,
) {
    let run = Rc::new(run);

    // The button's own signal, so it also works from the keyboard.
    let left_run = run.clone();
    let left_click = actions.left_click;
    button.connect_clicked(move |_| left_run(&left_click));

    for (mouse_button, click) in [
        (gtk::gdk::BUTTON_MIDDLE, actions.middle_click),
        (gtk::gdk::BUTTON_SECONDARY, actions.right_click),
    ] {
        let gesture = gtk::GestureClick::new();
        gesture.set_button(mouse_button);
        let run = run.clone();
        gesture.connect_released(move |_, _, _, _| run(&click));
        button.add_controller(gesture);
    }
}
