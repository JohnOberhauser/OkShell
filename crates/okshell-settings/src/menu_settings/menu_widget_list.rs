//! An editable list of menu widgets. Used for each menu and, nested, inside
//! containers. Widgets with settings open them on their own page.

use crate::menu_settings::menu_widget_config;
use crate::menu_settings::menu_widget_row::{MenuWidgetRowModel, MenuWidgetRowOutput};
use crate::settings_navigator::{PageId, SettingsNavigator};
use okshell_config::schema::menus::MenuWidget;
use okshell_i18n::t;
use relm4::factory::{DynamicIndex, FactoryVecDeque};
use relm4::gtk::gio;
use relm4::gtk::prelude::{ActionMapExt, BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub struct MenuWidgetListInit {
    pub title: String,
    /// Where this list lives, e.g. "Quick Settings menu" or
    /// "Quick Settings menu · Container". Shown under config pages opened from here.
    pub context: String,
    pub widgets: Vec<MenuWidget>,
    pub navigator: SettingsNavigator,
}

#[derive(Debug)]
pub struct MenuWidgetListModel {
    title: String,
    context: String,
    navigator: SettingsNavigator,
    widgets: FactoryVecDeque<MenuWidgetRowModel>,
    open_page: Option<PageId>,
}

#[derive(Debug)]
pub enum MenuWidgetListInput {
    AddWidget(MenuWidget),
    RemoveWidget(DynamicIndex),
    MoveUp(DynamicIndex),
    MoveDown(DynamicIndex),
    Configure(DynamicIndex),
    WidgetChanged(DynamicIndex, MenuWidget),
    SetWidgetsEffect(Vec<MenuWidget>),
}

#[derive(Debug)]
pub enum MenuWidgetListOutput {
    Changed(Vec<MenuWidget>),
}

#[relm4::component(pub)]
impl Component for MenuWidgetListModel {
    type CommandOutput = ();
    type Input = MenuWidgetListInput;
    type Output = MenuWidgetListOutput;
    type Init = MenuWidgetListInit;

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
                widget_list -> gtk::Box {
                    add_css_class: "settings-widget-list",
                    set_orientation: gtk::Orientation::Vertical,
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,

                    #[name = "add_button"]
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
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut widgets = FactoryVecDeque::builder()
            .launch(gtk::Box::new(gtk::Orientation::Vertical, 0))
            .forward(sender.input_sender(), |output| match output {
                MenuWidgetRowOutput::MoveUp(idx) => MenuWidgetListInput::MoveUp(idx),
                MenuWidgetRowOutput::MoveDown(idx) => MenuWidgetListInput::MoveDown(idx),
                MenuWidgetRowOutput::Remove(idx) => MenuWidgetListInput::RemoveWidget(idx),
                MenuWidgetRowOutput::Configure(idx) => MenuWidgetListInput::Configure(idx),
            });

        {
            let mut guard = widgets.guard();
            for w in init.widgets {
                guard.push_back(w);
            }
        }

        let model = MenuWidgetListModel {
            title: init.title,
            context: init.context,
            navigator: init.navigator,
            widgets,
            open_page: None,
        };

        let widget_list = model.widgets.widget();
        let view_widgets = view_output!();

        Self::build_add_menu(&view_widgets.add_button, &sender);

        ComponentParts {
            model,
            widgets: view_widgets,
        }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            MenuWidgetListInput::AddWidget(widget) => {
                self.widgets.guard().push_back(widget);
                self.emit_changed(&sender);
            }
            MenuWidgetListInput::RemoveWidget(index) => {
                self.widgets.guard().remove(index.current_index());
                self.emit_changed(&sender);
            }
            MenuWidgetListInput::MoveUp(index) => {
                let idx = index.current_index();
                if idx > 0 {
                    self.widgets.guard().move_to(idx, idx - 1);
                    self.emit_changed(&sender);
                }
            }
            MenuWidgetListInput::MoveDown(index) => {
                let idx = index.current_index();
                if idx + 1 < self.widgets.len() {
                    self.widgets.guard().move_to(idx, idx + 1);
                    self.emit_changed(&sender);
                }
            }
            MenuWidgetListInput::Configure(index) => {
                let Some(row) = self.widgets.get(index.current_index()) else {
                    return;
                };
                let widget = row.widget.clone();
                self.open_page = menu_widget_config::open_config_page(
                    &widget,
                    &self.navigator,
                    &self.context,
                    sender.input_sender(),
                    move |changed| MenuWidgetListInput::WidgetChanged(index.clone(), changed),
                );
            }
            MenuWidgetListInput::WidgetChanged(index, widget) => {
                let idx = index.current_index();
                if let Some(row) = self.widgets.guard().get_mut(idx) {
                    row.widget = widget;
                }
                self.emit_changed(&sender);
            }
            MenuWidgetListInput::SetWidgetsEffect(new_widgets) => {
                // The config store echoes our own edits back here. Rebuilding
                // would destroy the rows (and any open config page's target), so
                // skip when nothing differs.
                if self
                    .widgets
                    .iter()
                    .map(|row| &row.widget)
                    .eq(new_widgets.iter())
                {
                    return;
                }

                // Changed from outside (e.g. config file edited by hand). An open
                // config page would point at a row that no longer exists.
                if let Some(id) = self.open_page.take() {
                    self.navigator.close(id);
                }

                let mut guard = self.widgets.guard();
                guard.clear();
                for widget in new_widgets {
                    guard.push_back(widget);
                }
            }
        }
    }
}

impl MenuWidgetListModel {
    fn emit_changed(&self, sender: &ComponentSender<Self>) {
        let widgets: Vec<MenuWidget> = self.widgets.iter().map(|row| row.widget.clone()).collect();
        let _ = sender.output(MenuWidgetListOutput::Changed(widgets));
    }

    fn build_add_menu(button: &gtk::MenuButton, sender: &ComponentSender<Self>) {
        let menu = gio::Menu::new();
        let action_group = gio::SimpleActionGroup::new();

        for widget in MenuWidget::all_defaults() {
            let action_name = widget.action_name();
            let action = gio::SimpleAction::new(&action_name, None);

            let sender = sender.input_sender().clone();
            let widget_clone = widget.clone();
            action.connect_activate(move |_, _| {
                sender.emit(MenuWidgetListInput::AddWidget(widget_clone.clone()));
            });

            action_group.add_action(&action);
            menu.append(
                Some(&widget.display_name()),
                Some(&format!("menuwidget.{action_name}")),
            );
        }

        button.insert_action_group("menuwidget", Some(&action_group));
        button.set_menu_model(Some(&menu));
    }
}
