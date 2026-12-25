use okshell_config::schema::bars::{QuickSettingsConfig, QuickSettingsIcon};
use relm4::gtk::Orientation;
use relm4::gtk::prelude::{ButtonExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug, Clone)]
pub(crate) struct QuickSettingsModel {
    orientation: Orientation,
    icon_name: String,
}

#[derive(Debug)]
pub(crate) enum QuickSettingsInput {}

#[derive(Debug)]
pub(crate) enum QuickSettingOutput {
    Clicked,
}

pub(crate) struct QuickSettingsInit {
    pub(crate) orientation: Orientation,
    pub(crate) config: QuickSettingsConfig,
}

#[relm4::component(pub)]
impl Component for QuickSettingsModel {
    type CommandOutput = ();
    type Input = QuickSettingsInput;
    type Output = QuickSettingOutput;
    type Init = QuickSettingsInit;

    view! {
        #[root]
        gtk::Box {
            add_css_class: "quick-settings-bar-widget",
            set_hexpand: model.orientation == Orientation::Vertical,
            set_vexpand: model.orientation == Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                set_hexpand: false,
                set_vexpand: false,
                connect_clicked[sender] => move |_| {
                    sender.output(QuickSettingOutput::Clicked).unwrap_or_default();
                },

                #[name="image"]
                gtk::Image {
                    set_hexpand: true,
                    set_vexpand: true,
                    set_halign: gtk::Align::Center,
                    set_valign: gtk::Align::Center,
                    #[watch]
                    set_icon_name: Some(model.icon_name.as_str()),
                }
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = QuickSettingsModel {
            orientation: params.orientation,
            icon_name: get_icon_name(params.config.icon).to_string(),
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }
}

fn get_icon_name(icon: QuickSettingsIcon) -> &'static str {
    match icon {
        QuickSettingsIcon::Arch => "arch-symbolic",
        QuickSettingsIcon::Fedora => "fedora-symbolic",
        QuickSettingsIcon::Hyprland => "hyprland-symbolic",
        QuickSettingsIcon::Niri => "niri-symbolic",
        QuickSettingsIcon::Nix => "nix-symbolic",
        QuickSettingsIcon::Sway => "sway-symbolic",
        QuickSettingsIcon::Umbriel => "umbriel-symbolic",
    }
}
