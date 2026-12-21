use crate::bar_settings::widget_config;
use crate::reorder_list::{ReorderList, RowId};
use crate::settings_navigator::{PageId, SettingsNavigator};
use crate::widget_row::{WidgetRowInit, WidgetRowOutput, widget_row};
use okshell_config::schema::bars::BarWidget;
use okshell_i18n::t;
use relm4::gtk::gio;
use relm4::gtk::prelude::{ActionMapExt, BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarSection {
    Start,
    Center,
    End,
}

#[derive(Debug)]
pub struct WidgetSectionModel {
    title: String,
    /// Shown under the title of config pages opened from here, e.g. "Top bar · Left".
    context: String,
    navigator: SettingsNavigator,
    widgets: ReorderList<BarWidget>,
    open_page: Option<PageId>,
}

#[derive(Debug)]
pub enum WidgetSectionInput {
    AddWidget(BarWidget),
    RemoveWidget(RowId),
    /// Dragged into a new order.
    Reordered(Vec<RowId>),
    Configure(RowId),
    WidgetChanged(RowId, BarWidget),
    SetWidgetsEffect(Vec<BarWidget>),
}

#[derive(Debug)]
pub enum WidgetSectionOutput {
    Changed(Vec<BarWidget>),
}

pub struct WidgetSectionInit {
    pub title: String,
    pub context: String,
    pub widgets: Vec<BarWidget>,
    pub navigator: SettingsNavigator,
}

#[relm4::component(pub)]
impl Component for WidgetSectionModel {
    type CommandOutput = ();
    type Input = WidgetSectionInput;
    type Output = WidgetSectionOutput;
    type Init = WidgetSectionInit;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                set_css_classes: &["label-large-bold", "settings-section-title"],
                set_label: &model.title,
                set_halign: gtk::Align::Start,
            },

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,

                #[local_ref]
                widget_list -> gtk::Overlay {
                    add_css_class: "settings-widget-list",
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,

                    #[name = "add_widget_button"]
                    gtk::MenuButton {
                        add_css_class: "settings-add-button",
                        set_label: &t!("common-add-widget"),
                        set_halign: gtk::Align::Start,
                        set_always_show_arrow: false,
                    },
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let row_sender = sender.input_sender().clone();
        let widgets = ReorderList::new(
            params.widgets,
            move |id, widget: &BarWidget| {
                widget_row(
                    WidgetRowInit {
                        id,
                        title: widget.display_name(),
                        configurable: widget_config::has_config(widget),
                    },
                    &row_sender,
                    |output| match output {
                        WidgetRowOutput::Remove(id) => WidgetSectionInput::RemoveWidget(id),
                        WidgetRowOutput::Configure(id) => WidgetSectionInput::Configure(id),
                    },
                )
            },
            sender.input_sender(),
            WidgetSectionInput::Reordered,
        );

        let model = WidgetSectionModel {
            title: params.title,
            context: params.context,
            navigator: params.navigator,
            widgets,
            open_page: None,
        };

        let widget_list = model.widgets.widget();
        let widgets_view = view_output!();

        Self::build_add_menu(&widgets_view.add_widget_button, &sender);

        ComponentParts {
            model,
            widgets: widgets_view,
        }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            WidgetSectionInput::AddWidget(widget) => {
                self.widgets.push(widget);
                self.emit_changed(&sender);
            }
            WidgetSectionInput::RemoveWidget(id) => {
                self.widgets.remove(id);
                self.emit_changed(&sender);
            }
            WidgetSectionInput::Reordered(order) => {
                if self.widgets.apply_order(&order) {
                    self.emit_changed(&sender);
                }
            }
            WidgetSectionInput::Configure(id) => {
                let Some(widget) = self.widgets.get(id).cloned() else {
                    return;
                };
                let page = widget_config::build_config_page(
                    &widget,
                    sender.input_sender(),
                    move |changed| WidgetSectionInput::WidgetChanged(id, changed),
                );
                if let Some(page) = page {
                    let id = self.navigator.push(
                        &widget.display_name(),
                        Some(self.context.as_str()),
                        &page.widget,
                        Some(page.keepalive),
                    );
                    self.open_page = Some(id);
                }
            }
            WidgetSectionInput::WidgetChanged(id, widget) => {
                self.widgets.set(id, widget);
                self.emit_changed(&sender);
            }
            WidgetSectionInput::SetWidgetsEffect(new_widgets) => {
                // The config store echoes our own edits back here. Rebuilding
                // would destroy the rows, so skip when nothing differs.
                if self.widgets.iter().eq(new_widgets.iter()) {
                    return;
                }

                // Changed from outside (e.g. config file edited by hand). An open
                // config page would point at a row that no longer exists.
                if let Some(id) = self.open_page.take() {
                    self.navigator.close(id);
                }

                self.widgets.replace(new_widgets);
            }
        }
    }
}

impl WidgetSectionModel {
    fn emit_changed(&self, sender: &ComponentSender<Self>) {
        let widgets: Vec<BarWidget> = self.widgets.iter().cloned().collect();
        let _ = sender.output(WidgetSectionOutput::Changed(widgets));
    }

    fn build_add_menu(button: &gtk::MenuButton, sender: &ComponentSender<Self>) {
        let menu = gio::Menu::new();
        let action_group = gio::SimpleActionGroup::new();

        for widget in BarWidget::all_defaults() {
            let action_name = widget.action_name();
            let action = gio::SimpleAction::new(&action_name, None);

            let sender = sender.input_sender().clone();
            let widget_clone = widget.clone();
            action.connect_activate(move |_, _| {
                sender.emit(WidgetSectionInput::AddWidget(widget_clone.clone()));
            });

            action_group.add_action(&action);
            menu.append(
                Some(&widget.display_name()),
                Some(&format!("widget.{action_name}")),
            );
        }

        button.insert_action_group("widget", Some(&action_group));
        button.set_menu_model(Some(&menu));
    }
}
