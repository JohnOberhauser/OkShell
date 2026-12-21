use relm4::gtk::{self, glib, prelude::*};

/// A two digit field with its buttons above and below, narrow enough for three
/// of them to fit in a menu.
#[relm4::widget_template(pub(crate))]
impl relm4::WidgetTemplate for TimeSpin {
    view! {
        gtk::SpinButton {
            add_css_class: "clock-tools-spin",
            set_orientation: gtk::Orientation::Vertical,
            set_increments: (1.0, 10.0),
            set_numeric: true,
            set_wrap: true,
            set_width_chars: 2,
            set_max_width_chars: 2,
            set_alignment: 0.5,
            connect_output => |spin| {
                spin.set_text(&format!("{:02}", spin.value_as_int()));
                glib::Propagation::Stop
            },
        }
    }
}

/// The value of a field, including typed text that is not confirmed yet.
pub(crate) fn read_spin(spin: &gtk::SpinButton) -> i32 {
    spin.update();
    spin.value_as_int()
}
