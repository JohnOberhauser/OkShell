//! One row in a list of widgets: a drag handle, the name, and buttons to
//! configure and remove it. Settings open on their own page.

use crate::reorder_list::{DraggableRow, RowId, drag_handle};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_i18n::t;
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Sender, SimpleComponent, gtk,
};
use std::fmt::Debug;

pub struct WidgetRowInit {
    pub id: RowId,
    pub title: String,
    /// Whether to show the settings button.
    pub configurable: bool,
}

#[derive(Debug)]
pub struct WidgetRowModel {
    title: String,
    configurable: bool,
}

#[derive(Debug)]
pub enum WidgetRowOutput {
    Remove(RowId),
    Configure(RowId),
}

#[relm4::component(pub)]
impl SimpleComponent for WidgetRowModel {
    type Init = WidgetRowInit;
    type Input = ();
    type Output = WidgetRowOutput;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-row",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 8,

            #[local_ref]
            handle -> gtk::Image {},

            gtk::Label {
                set_css_classes: &["label-medium", "settings-row-title"],
                set_hexpand: true,
                set_halign: gtk::Align::Start,
                set_valign: gtk::Align::Center,
                set_label: &model.title,
            },

            // Optional, so it sits before the remove button: that
            // then lines up at the right edge on every row.
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "settings-symbolic",
                set_tooltip_text: Some(&t!("common-settings")),
                set_valign: gtk::Align::Center,
                set_visible: model.configurable,
                connect_clicked[sender] => move |_| {
                    let _ = sender.output(WidgetRowOutput::Configure(id));
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some(&t!("common-remove")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender] => move |_| {
                    let _ = sender.output(WidgetRowOutput::Remove(id));
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let id = init.id;
        let model = WidgetRowModel {
            title: init.title,
            configurable: init.configurable,
        };
        let handle = &drag_handle();
        let widgets = view_output!();
        ComponentParts { model, widgets }
    }
}

/// Builds a row for a `ReorderList`, sending what happens on it to the list's owner.
pub fn widget_row<M: Debug + 'static>(
    init: WidgetRowInit,
    sender: &Sender<M>,
    to_message: fn(WidgetRowOutput) -> M,
) -> Box<dyn GenericWidgetController> {
    let controller = WidgetRowModel::builder()
        .launch(init)
        .forward(sender, to_message);
    let handle = controller.widgets().handle.clone();
    Box::new(DraggableRow::new(controller, handle))
}
