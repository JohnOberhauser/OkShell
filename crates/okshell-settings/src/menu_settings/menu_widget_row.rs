//! One row in a menu widget list. Settings open on their own page.

use crate::menu_settings::menu_widget_config;
use okshell_config::schema::menu_widgets::MenuWidget;
use relm4::factory::{DynamicIndex, FactoryComponent};
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{FactorySender, gtk};

#[derive(Debug)]
pub struct MenuWidgetRowModel {
    pub widget: MenuWidget,
    configurable: bool,
}

#[derive(Debug)]
pub enum MenuWidgetRowOutput {
    MoveUp(DynamicIndex),
    MoveDown(DynamicIndex),
    Remove(DynamicIndex),
    Configure(DynamicIndex),
}

#[relm4::factory(pub)]
impl FactoryComponent for MenuWidgetRowModel {
    type Init = MenuWidget;
    type Input = ();
    type Output = MenuWidgetRowOutput;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "settings-row",
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 8,

            gtk::Label {
                set_css_classes: &["label-medium", "settings-row-title"],
                set_hexpand: true,
                set_halign: gtk::Align::Start,
                set_valign: gtk::Align::Center,
                set_label: self.widget.display_name(),
            },

            // Optional, so it sits before the fixed up/down/remove buttons:
            // those then line up at the right edge on every row.
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "settings-symbolic",
                set_tooltip_text: Some("Settings"),
                set_valign: gtk::Align::Center,
                set_visible: self.configurable,
                connect_clicked[sender, index] => move |_| {
                    sender.output(MenuWidgetRowOutput::Configure(index.clone())).unwrap();
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-up-symbolic",
                set_tooltip_text: Some("Move up"),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(MenuWidgetRowOutput::MoveUp(index.clone())).unwrap();
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-down-symbolic",
                set_tooltip_text: Some("Move down"),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(MenuWidgetRowOutput::MoveDown(index.clone())).unwrap();
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some("Remove"),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(MenuWidgetRowOutput::Remove(index.clone())).unwrap();
                },
            },
        }
    }

    fn init_model(widget: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let configurable = menu_widget_config::has_config(&widget);
        Self {
            widget,
            configurable,
        }
    }
}
