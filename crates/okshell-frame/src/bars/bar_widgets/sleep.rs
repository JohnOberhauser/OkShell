use okshell_session::sleep::{SleepAction, lock_and_sleep};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

/// Suspends or hibernates. Hidden when the system can't do it.
#[derive(Debug, Clone)]
pub(crate) struct SleepModel {
    action: SleepAction,
    available: bool,
    orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum SleepInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum SleepOutput {
    CloseMenu,
}

pub(crate) struct SleepInit {
    pub(crate) action: SleepAction,
    pub(crate) orientation: Orientation,
}

#[derive(Debug)]
pub(crate) enum SleepCommandOutput {
    Available(bool),
}

#[relm4::component(pub)]
impl Component for SleepModel {
    type CommandOutput = SleepCommandOutput;
    type Input = SleepInput;
    type Output = SleepOutput;
    type Init = SleepInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: match model.action {
                SleepAction::Suspend => "suspend-bar-widget",
                SleepAction::Hibernate => "hibernate-bar-widget",
            },
            #[watch]
            set_visible: model.available,
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.input(SleepInput::Clicked);
                },

                #[name="image"]
                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some(model.action.icon_name()),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = SleepModel {
            action: params.action,
            available: false,
            orientation: params.orientation,
        };

        let widgets = view_output!();

        let action = params.action;
        sender.oneshot_command(async move {
            SleepCommandOutput::Available(action.is_available().await)
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            SleepInput::Clicked => {
                let _ = sender.output(SleepOutput::CloseMenu);
                lock_and_sleep(self.action);
            }
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            SleepCommandOutput::Available(available) => self.available = available,
        }
    }
}
