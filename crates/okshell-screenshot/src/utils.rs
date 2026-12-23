use crate::OutputInfo;
use gtk4::prelude::{Cast, ListModelExt, MonitorExt};
use okshell_services::compositor_service;
use relm4::gtk::gdk;
use std::path::{Path, PathBuf};

/// Try to find the GDK monitor matching an output by connector name.
pub(crate) fn find_gdk_monitor(
    monitors: &gdk::gio::ListModel,
    output: &OutputInfo,
) -> Option<gdk::Monitor> {
    for i in 0..monitors.n_items() {
        if let Some(obj) = monitors.item(i)
            && let Ok(monitor) = obj.downcast::<gdk::Monitor>()
            && monitor.connector().as_deref() == Some(&output.name)
        {
            return Some(monitor);
        }
    }
    None
}

/// `<dir>/<timestamp>_screenshot.png`.
pub(crate) fn screenshot_path(dir: &Path) -> PathBuf {
    dir.join(format!("{}_screenshot.png", timestamp("screenshot")))
}

/// `<dir>/<timestamp>_record.mp4`.
pub(crate) fn recording_path(dir: &Path) -> PathBuf {
    dir.join(format!("{}_record.mp4", timestamp("record")))
}

fn timestamp(fallback: &str) -> String {
    time::OffsetDateTime::now_utc()
        .format(
            &time::format_description::parse_borrowed::<2>(
                "[year]_[month]_[day]_[hour]_[minute]_[second]",
            )
            .unwrap(),
        )
        .unwrap_or_else(|_| fallback.into())
}

/// All connected outputs, according to the compositor.
pub fn query_outputs() -> crate::common::Result<Vec<OutputInfo>> {
    Ok(compositor_service()
        .outputs()
        .into_iter()
        .map(|o| OutputInfo {
            name: o.name,
            x: o.x,
            y: o.y,
            width: o.width,
            height: o.height,
            scale: o.scale,
        })
        .collect())
}
