use crate::reorder_list::{ReorderList, RowId};
use crate::widget_row::{WidgetRowInit, WidgetRowOutput, widget_row};
use okshell_config::schema::menus::QuickActionWidget;
use okshell_i18n::t;
use relm4::gtk::gio;
use relm4::gtk::prelude::{ActionMapExt, BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub struct QuickActionListModel {
    actions: ReorderList<QuickActionWidget>,
}

#[derive(Debug)]
pub enum QuickActionListInput {
    AddAction(QuickActionWidget),
    RemoveAction(RowId),
    /// Dragged into a new order.
    Reordered(Vec<RowId>),
}

#[derive(Debug)]
pub enum QuickActionListOutput {
    Changed(Vec<QuickActionWidget>),
}

#[relm4::component(pub)]
impl Component for QuickActionListModel {
    type CommandOutput = ();
    type Input = QuickActionListInput;
    type Output = QuickActionListOutput;
    type Init = Vec<QuickActionWidget>;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                set_css_classes: &["label-large-bold", "settings-section-title"],
                set_label: &t!("menus-quick-actions-section"),
                set_halign: gtk::Align::Start,
            },

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,

                #[local_ref]
                action_list -> gtk::Overlay {
                    add_css_class: "settings-widget-list",
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,

                    #[name = "add_action_button"]
                    gtk::MenuButton {
                        add_css_class: "settings-add-button",
                        set_label: &t!("menus-quick-actions-add-action"),
                        set_halign: gtk::Align::Start,
                        set_always_show_arrow: false,
                        #[watch]
                        set_sensitive: model.has_unselected_actions(),
                    },
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let row_sender = sender.input_sender().clone();
        let actions = ReorderList::new(
            init,
            move |id, action: &QuickActionWidget| {
                widget_row(
                    WidgetRowInit {
                        id,
                        title: action.display_name(),
                        configurable: false,
                    },
                    &row_sender,
                    |output| match output {
                        WidgetRowOutput::Remove(id) => QuickActionListInput::RemoveAction(id),
                        WidgetRowOutput::Configure(_) => {
                            unreachable!("quick action rows have no settings button")
                        }
                    },
                )
            },
            sender.input_sender(),
            QuickActionListInput::Reordered,
        );

        let model = QuickActionListModel { actions };

        let action_list = model.actions.widget();
        let widgets = view_output!();

        // Only offer actions that aren't already in the list.
        model.rebuild_add_menu(&widgets, &sender);

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            QuickActionListInput::AddAction(action) => {
                self.actions.push(action);
                self.emit_changed(&sender);
                self.rebuild_add_menu(widgets, &sender);
            }
            QuickActionListInput::RemoveAction(id) => {
                self.actions.remove(id);
                self.emit_changed(&sender);
                self.rebuild_add_menu(widgets, &sender);
            }
            QuickActionListInput::Reordered(order) => {
                if self.actions.apply_order(&order) {
                    self.emit_changed(&sender);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl QuickActionListModel {
    fn emit_changed(&self, sender: &ComponentSender<Self>) {
        let actions: Vec<QuickActionWidget> = self.actions.iter().cloned().collect();
        let _ = sender.output(QuickActionListOutput::Changed(actions));
    }

    fn is_selected(&self, action: &QuickActionWidget) -> bool {
        self.actions.iter().any(|selected| selected == action)
    }

    fn has_unselected_actions(&self) -> bool {
        QuickActionWidget::all_defaults()
            .iter()
            .any(|action| !self.is_selected(action))
    }

    fn rebuild_add_menu(
        &self,
        widgets: &<Self as Component>::Widgets,
        sender: &ComponentSender<Self>,
    ) {
        let menu = gio::Menu::new();
        let action_group = gio::SimpleActionGroup::new();

        for action in QuickActionWidget::all_defaults() {
            if self.is_selected(&action) {
                continue;
            }

            let action_name = action.action_name();
            let gio_action = gio::SimpleAction::new(&action_name, None);

            let sender = sender.input_sender().clone();
            let action_clone = action.clone();
            gio_action.connect_activate(move |_, _| {
                sender.emit(QuickActionListInput::AddAction(action_clone.clone()));
            });

            action_group.add_action(&gio_action);
            menu.append(
                Some(&action.display_name()),
                Some(&format!("quickaction.{action_name}")),
            );
        }

        widgets
            .add_action_button
            .insert_action_group("quickaction", Some(&action_group));
        widgets.add_action_button.set_menu_model(Some(&menu));
    }
}
