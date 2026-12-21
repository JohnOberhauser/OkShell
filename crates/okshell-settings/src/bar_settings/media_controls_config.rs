use crate::reorder_list::{ReorderList, RowId};
use crate::widget_row::{WidgetRowInit, WidgetRowOutput, widget_row};
use okshell_config::schema::bars::{MediaControlButton, MediaControlsConfig};
use okshell_i18n::t;
use relm4::gtk::gio;
use relm4::gtk::prelude::{ActionMapExt, BoxExt, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
/// Picks and orders the buttons of a media controls bar widget.
pub struct MediaControlsConfigModel {
    buttons: ReorderList<MediaControlButton>,
}

#[derive(Debug)]
pub enum MediaControlsConfigInput {
    AddButton(MediaControlButton),
    RemoveButton(RowId),
    /// Dragged into a new order.
    Reordered(Vec<RowId>),
}

#[derive(Debug)]
pub enum MediaControlsConfigOutput {
    Changed(MediaControlsConfig),
}

#[relm4::component(pub)]
impl Component for MediaControlsConfigModel {
    type CommandOutput = ();
    type Input = MediaControlsConfigInput;
    type Output = MediaControlsConfigOutput;
    type Init = MediaControlsConfig;

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 8,

            gtk::Label {
                set_css_classes: &["label-large-bold", "settings-section-title"],
                set_label: &t!("bar-media-controls-section"),
                set_halign: gtk::Align::Start,
            },

            gtk::Box {
                add_css_class: "settings-group",
                set_orientation: gtk::Orientation::Vertical,

                #[local_ref]
                button_list -> gtk::Overlay {
                    add_css_class: "settings-widget-list",
                },

                gtk::Box {
                    add_css_class: "settings-row",
                    set_orientation: gtk::Orientation::Horizontal,

                    #[name = "add_button"]
                    gtk::MenuButton {
                        add_css_class: "settings-add-button",
                        set_label: &t!("bar-media-controls-add-button"),
                        set_halign: gtk::Align::Start,
                        set_always_show_arrow: false,
                        #[watch]
                        set_sensitive: model.has_unselected_buttons(),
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
        let buttons = ReorderList::new(
            init.buttons,
            move |id, button: &MediaControlButton| {
                widget_row(
                    WidgetRowInit {
                        id,
                        title: button.display_name(),
                        configurable: false,
                    },
                    &row_sender,
                    |output| match output {
                        WidgetRowOutput::Remove(id) => MediaControlsConfigInput::RemoveButton(id),
                        WidgetRowOutput::Configure(_) => {
                            unreachable!("media control rows have no settings button")
                        }
                    },
                )
            },
            sender.input_sender(),
            MediaControlsConfigInput::Reordered,
        );

        let model = MediaControlsConfigModel { buttons };

        let button_list = model.buttons.widget();
        let widgets = view_output!();

        // Only offer buttons that aren't already in the list.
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
            MediaControlsConfigInput::AddButton(button) => {
                self.buttons.push(button);
                self.emit_changed(&sender);
                self.rebuild_add_menu(widgets, &sender);
            }
            MediaControlsConfigInput::RemoveButton(id) => {
                self.buttons.remove(id);
                self.emit_changed(&sender);
                self.rebuild_add_menu(widgets, &sender);
            }
            MediaControlsConfigInput::Reordered(order) => {
                if self.buttons.apply_order(&order) {
                    self.emit_changed(&sender);
                }
            }
        }

        self.update_view(widgets, sender);
    }
}

impl MediaControlsConfigModel {
    fn emit_changed(&self, sender: &ComponentSender<Self>) {
        let buttons = self.buttons.iter().copied().collect();
        let _ = sender.output(MediaControlsConfigOutput::Changed(MediaControlsConfig {
            buttons,
        }));
    }

    fn is_selected(&self, button: &MediaControlButton) -> bool {
        self.buttons.iter().any(|selected| selected == button)
    }

    fn has_unselected_buttons(&self) -> bool {
        MediaControlButton::all_defaults()
            .iter()
            .any(|button| !self.is_selected(button))
    }

    fn rebuild_add_menu(
        &self,
        widgets: &<Self as Component>::Widgets,
        sender: &ComponentSender<Self>,
    ) {
        let menu = gio::Menu::new();
        let action_group = gio::SimpleActionGroup::new();

        for button in MediaControlButton::all_defaults() {
            if self.is_selected(&button) {
                continue;
            }

            let action_name = button.action_name();
            let gio_action = gio::SimpleAction::new(&action_name, None);

            let sender = sender.input_sender().clone();
            gio_action.connect_activate(move |_, _| {
                sender.emit(MediaControlsConfigInput::AddButton(button));
            });

            action_group.add_action(&gio_action);
            menu.append(
                Some(&button.display_name()),
                Some(&format!("mediacontrol.{action_name}")),
            );
        }

        widgets
            .add_button
            .insert_action_group("mediacontrol", Some(&action_group));
        widgets.add_button.set_menu_model(Some(&menu));
    }
}
