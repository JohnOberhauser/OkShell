//! A settings row with a color swatch that opens another page.

use crate::theme_settings::color_swatch::set_swatch_color;
use relm4::factory::{DynamicIndex, FactoryComponent, FactorySender, FactoryVecDeque};
use relm4::gtk;
use relm4::gtk::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ColorLink {
    pub(super) title: String,
    pub(super) subtitle: String,
    pub(super) value: String,
    /// No swatch is shown without one.
    pub(super) hex: Option<String>,
}

/// Shows `links`, keeping the existing rows (and keyboard focus) if their number
/// didn't change.
pub(super) fn show_links(rows: &mut FactoryVecDeque<ColorLinkRow>, links: Vec<ColorLink>) {
    if rows.len() == links.len() {
        for (index, link) in links.into_iter().enumerate() {
            rows.send(index, link);
        }
    } else {
        let mut guard = rows.guard();
        guard.clear();
        for link in links {
            guard.push_back(link);
        }
    }
}

#[derive(Debug)]
pub(super) struct ColorLinkRow {
    link: ColorLink,
}

#[relm4::factory(pub(super))]
impl FactoryComponent for ColorLinkRow {
    type Init = ColorLink;
    type Input = ColorLink;
    /// The position of the clicked row.
    type Output = usize;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &["settings-row", "settings-nav-row"],
            connect_clicked[sender, index] => move |_| {
                let _ = sender.output(index.current_index());
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,
                set_spacing: 16,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_hexpand: true,
                    set_valign: gtk::Align::Center,

                    gtk::Label {
                        set_css_classes: &["label-medium", "settings-row-title"],
                        #[watch]
                        set_label: &self.link.title,
                        set_halign: gtk::Align::Start,
                        set_ellipsize: gtk::pango::EllipsizeMode::End,
                    },
                    gtk::Label {
                        set_css_classes: &["label-small", "settings-row-subtitle"],
                        #[watch]
                        set_label: &self.link.subtitle,
                        #[watch]
                        set_visible: !self.link.subtitle.is_empty(),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                    },
                },

                gtk::Label {
                    set_css_classes: &["label-small", "settings-row-subtitle"],
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_label: &self.link.value,
                },

                #[name = "swatch"]
                gtk::DrawingArea {
                    add_css_class: "settings-color-swatch",
                    set_size_request: (24, 24),
                    set_valign: gtk::Align::Center,
                    set_overflow: gtk::Overflow::Hidden,
                    #[watch]
                    set_visible: self.link.hex.is_some(),
                },

                gtk::Image {
                    set_icon_name: Some("menu-right-symbolic"),
                    set_valign: gtk::Align::Center,
                },
            },
        }
    }

    fn init_model(link: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        Self { link }
    }

    fn init_widgets(
        &mut self,
        index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &gtk::Widget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        if let Some(hex) = &self.link.hex {
            set_swatch_color(&widgets.swatch, hex);
        }
        widgets
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        link: Self::Input,
        sender: FactorySender<Self>,
    ) {
        if link == self.link {
            return;
        }
        if let Some(hex) = &link.hex {
            set_swatch_color(&widgets.swatch, hex);
        }
        self.link = link;
        self.update_view(widgets, sender);
    }
}
