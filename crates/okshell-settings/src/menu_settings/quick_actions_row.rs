use okshell_config::schema::menus::QuickActionWidget;
use okshell_i18n::t;
use relm4::factory::{DynamicIndex, FactoryComponent};
use relm4::gtk::prelude::{BoxExt, ButtonExt, OrientableExt, WidgetExt};
use relm4::{FactorySender, gtk};

#[derive(Debug)]
pub struct QuickActionRowModel {
    pub action: QuickActionWidget,
}

#[derive(Debug)]
pub enum QuickActionRowOutput {
    MoveUp(DynamicIndex),
    MoveDown(DynamicIndex),
    Remove(DynamicIndex),
}

#[relm4::factory(pub)]
impl FactoryComponent for QuickActionRowModel {
    type Init = QuickActionWidget;
    type Input = ();
    type Output = QuickActionRowOutput;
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
                set_label: &self.action.display_name(),
            },

            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-up-symbolic",
                set_tooltip_text: Some(&t!("common-move-up")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(QuickActionRowOutput::MoveUp(index.clone())).unwrap();
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "menu-down-symbolic",
                set_tooltip_text: Some(&t!("common-move-down")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(QuickActionRowOutput::MoveDown(index.clone())).unwrap();
                },
            },
            gtk::Button {
                add_css_class: "ok-button-surface-container-low",
                set_icon_name: "close-symbolic",
                set_tooltip_text: Some(&t!("common-remove")),
                set_valign: gtk::Align::Center,
                connect_clicked[sender, index] => move |_| {
                    sender.output(QuickActionRowOutput::Remove(index.clone())).unwrap();
                },
            },
        }
    }

    fn init_model(action: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        Self { action }
    }
}
