use relm4::gtk;
use relm4::gtk::gdk;
use relm4::gtk::prelude::*;

/// Fills `area` with `hex`. Pair with the `settings-color-swatch` CSS class.
pub(super) fn set_swatch_color(area: &gtk::DrawingArea, hex: &str) {
    let color = gdk::RGBA::parse(hex).ok();
    area.set_draw_func(move |_, cr, _, _| {
        if let Some(color) = color {
            cr.set_source_rgba(
                color.red() as f64,
                color.green() as f64,
                color.blue() as f64,
                color.alpha() as f64,
            );
            let _ = cr.paint();
        }
    });
}
