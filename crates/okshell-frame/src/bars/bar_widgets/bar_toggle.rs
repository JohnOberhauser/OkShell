use okshell_common::shell_commands::{ShellCommand, send_shell_command};
use okshell_config::schema::bar_toggle::{BarToggleAction, BarToggleConfig};
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct BarToggleModel {
    config: BarToggleConfig,
}

#[derive(Debug)]
pub(crate) enum BarToggleInput {
    Clicked,
}

#[derive(Debug)]
pub(crate) enum BarToggleOutput {}

pub(crate) struct BarToggleInit {
    pub orientation: gtk::Orientation,
    pub config: BarToggleConfig,
}

#[relm4::component(pub)]
impl Component for BarToggleModel {
    type CommandOutput = ();
    type Input = BarToggleInput;
    type Output = BarToggleOutput;
    type Init = BarToggleInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "bar-toggle-bar-widget",
            set_hexpand: params.orientation == gtk::Orientation::Vertical,
            set_vexpand: params.orientation == gtk::Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                set_tooltip_text: Some(model.config.action.display_name()),
                connect_clicked[sender] => move |_| {
                    sender.input(BarToggleInput::Clicked);
                },

                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    set_icon_name: Some("sidebar-symbolic"),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = BarToggleModel {
            config: params.config.clone(),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            BarToggleInput::Clicked => {
                send_shell_command(shell_command(&self.config));
            }
        }
    }
}

fn shell_command(config: &BarToggleConfig) -> ShellCommand {
    let exclude = config.exclude_hidden_by_default;
    match config.action {
        BarToggleAction::ToggleAll => ShellCommand::BarToggleAll(exclude),
        BarToggleAction::RevealAll => ShellCommand::BarRevealAll(exclude),
        BarToggleAction::HideAll => ShellCommand::BarHideAll(exclude),
        BarToggleAction::Top => ShellCommand::BarToggleTop,
        BarToggleAction::Bottom => ShellCommand::BarToggleBottom,
        BarToggleAction::Left => ShellCommand::BarToggleLeft,
        BarToggleAction::Right => ShellCommand::BarToggleRight,
    }
}
