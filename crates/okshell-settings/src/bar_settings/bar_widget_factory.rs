use crate::bar_settings::widget_config;
use okshell_config::schema::bars::BarWidget;
use okshell_i18n::t;
use relm4::factory::{DynamicIndex, FactoryComponent};
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{FactorySender, gtk};

/// One row in a widget list. Widgets with settings get a chevron that opens
/// their config on its own page; nothing is nested inline.
#[derive(Debug)]
pub struct ActiveWidgetModel {
    pub widget: BarWidget,
    configurable: bool,
}

#[derive(Debug)]
pub enum ActiveWidgetOutput {
    MoveUp(DynamicIndex),
    MoveDown(DynamicIndex),
    Remove(DynamicIndex),
    Configure(DynamicIndex),
}

#[relm4::factory(pub)]
impl FactoryComponent for ActiveWidgetModel {
    type Init = BarWidget;
    type Input = ();
    type Output = ActiveWidgetOutput;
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
                #[watch]
                set_label: &self.widget.display_name(),
            },

            // Optional, so it sits before the fixed up/down/remove buttons:
            // those then line up at the right edge on every row.
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "settings-symbolic",
                set_tooltip_text: Some(&t!("common-settings")),
                set_valign: gtk::Align::Center,
                set_visible: self.configurable,
                connect_clicked[sender, index] => move |_| {
                    sender.output(ActiveWidgetOutput::Configure(index.clone())).unwrap();
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-up-symbolic",
                set_tooltip_text: Some(&t!("common-move-up")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(ActiveWidgetOutput::MoveUp(index.clone())).unwrap();
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-down-symbolic",
                set_tooltip_text: Some(&t!("common-move-down")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(ActiveWidgetOutput::MoveDown(index.clone())).unwrap();
                },
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some(&t!("common-remove")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(ActiveWidgetOutput::Remove(index.clone())).unwrap();
                },
            },

        }
    }

    fn init_model(widget: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let configurable = widget_config::has_config(&widget);
        Self {
            widget,
            configurable,
        }
    }
}
