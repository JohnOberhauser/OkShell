use crate::bars::bar_widgets::system_tray_item::SystemTrayItemModel;
use crate::common_widgets::slide_toggle::SlideToggle;
use okshell_common::dynamic_box::dynamic_box::{
    DynamicBoxFactory, DynamicBoxInit, DynamicBoxInput, DynamicBoxModel,
};
use okshell_common::dynamic_box::generic_widget_controller::GenericWidgetController;
use okshell_common::watch;
use okshell_config::schema::bars::TrayConfig;
use okshell_services::sys_tray_service;
use relm4::gtk::prelude::*;
use relm4::gtk::{Orientation, RevealerTransitionType};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::sync::Arc;
use wayle_systray::core::item::TrayItem;

pub(crate) struct SystemTrayModel {
    dynamic_box: Controller<DynamicBoxModel<Arc<TrayItem>, usize>>,
    revealed: bool,
    orientation: Orientation,
    reversed: bool,
    always_expanded: bool,
    toggle: SlideToggle,
}

#[derive(Debug)]
pub(crate) enum SystemTrayInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum SystemTrayOutput {}

pub(crate) struct SystemTrayInit {
    pub(crate) orientation: Orientation,
    pub(crate) config: TrayConfig,
}

#[derive(Debug)]
pub(crate) enum SystemTrayCommandOutput {
    ItemsChanged(Vec<Arc<TrayItem>>),
}

#[relm4::component(pub)]
impl Component for SystemTrayModel {
    type CommandOutput = SystemTrayCommandOutput;
    type Input = SystemTrayInput;
    type Output = SystemTrayOutput;
    type Init = SystemTrayInit;

    view! {
        #[root]
        gtk::Revealer {
            #[name = "content"]
            gtk::Box {
                add_css_class: "system-tray-bar-widget",
                set_hexpand: model.orientation == Orientation::Vertical,
                set_vexpand: model.orientation == Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                #[name = "revealer"]
                gtk::Revealer {
                    set_transition_type: match (model.orientation, model.reversed) {
                        (Orientation::Vertical, false) => RevealerTransitionType::SlideDown,
                        (Orientation::Vertical, true) => RevealerTransitionType::SlideUp,
                        (_, false) => RevealerTransitionType::SlideRight,
                        (_, true) => RevealerTransitionType::SlideLeft,
                    },
                    #[watch]
                    set_reveal_child: model.revealed,

                    #[name = "system_tray_box"]
                    gtk::Box {},
                },

                #[name = "button"]
                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                    set_visible: !model.always_expanded,
                    set_hexpand: false,
                    set_vexpand: false,
                    connect_clicked[sender] => move |_| {
                        sender.input(SystemTrayInput::Clicked);
                    },

                    #[name="image"]
                    gtk::Image {
                        set_hexpand: true,
                        set_vexpand: true,
                        set_halign: gtk::Align::Center,
                        set_valign: gtk::Align::Center,
                        set_icon_name: Some("tray-symbolic"),
                    }
                }
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        Self::spawn_system_tray_watcher(&sender);

        let factory = DynamicBoxFactory::<Arc<TrayItem>, usize> {
            // Not the item's own ID: apps can share one, and an app that restarts
            // keeps it but is a new item.
            id: Box::new(|item| Arc::as_ptr(item) as usize),
            create: Box::new(move |item| {
                let controller: Controller<SystemTrayItemModel> =
                    SystemTrayItemModel::builder().launch(item.clone()).detach();
                Box::new(controller) as Box<dyn GenericWidgetController>
            }),
            update: None,
        };

        let reversed = params.config.reverse_expand_direction;
        let always_expanded = params.config.always_expanded;

        let transition_type = match (params.orientation, reversed) {
            (Orientation::Vertical, false) => RevealerTransitionType::SwingDown,
            (Orientation::Vertical, true) => RevealerTransitionType::SwingUp,
            (_, false) => RevealerTransitionType::SwingRight,
            (_, true) => RevealerTransitionType::SwingLeft,
        };

        let dynamic: Controller<DynamicBoxModel<Arc<TrayItem>, usize>> = DynamicBoxModel::builder()
            .launch(DynamicBoxInit {
                factory,
                orientation: params.orientation,
                spacing: 0,
                transition_type,
                transition_duration_ms: 200,
                reverse: false,
                retain_entries: false,
                allow_drag_and_drop: false,
            })
            .detach();

        let model = SystemTrayModel {
            dynamic_box: dynamic,
            revealed: always_expanded,
            orientation: params.orientation,
            reversed,
            always_expanded,
            toggle: SlideToggle::new(&root, params.orientation),
        };

        let widgets = view_output!();

        widgets.content.set_orientation(params.orientation);

        // Items sit after the button by default; when reversed, move them
        // before it so they expand out the other side.
        if !reversed {
            widgets
                .content
                .reorder_child_after(&widgets.revealer, Some(&widgets.button));
        }

        widgets.system_tray_box.append(model.dynamic_box.widget());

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
            SystemTrayInput::Clicked => {
                self.revealed = !self.revealed;
            }
        }
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        _widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            SystemTrayCommandOutput::ItemsChanged(items) => {
                self.toggle.set_shown(!items.is_empty());
                self.dynamic_box
                    .sender()
                    .send(DynamicBoxInput::SetItems(items))
                    .unwrap();
            }
        }
    }
}

impl SystemTrayModel {
    fn spawn_system_tray_watcher(sender: &ComponentSender<Self>) {
        let service = sys_tray_service();
        let items = service.items.clone();

        watch!(sender, [items.watch()], |out| {
            let _ = out.send(SystemTrayCommandOutput::ItemsChanged(items.get()));
        })
    }
}
