use crate::about::AboutModel;
use crate::alert_sound_settings::AlertSoundSettingsModel;
use crate::bar_settings::bar_settings::{BarSettingsInit, BarSettingsInput, BarSettingsModel};
use crate::bluetooth_settings::bluetooth_settings::{
    BluetoothSettingsInput, BluetoothSettingsModel,
};
use crate::general_settings::{GeneralSettingsInit, GeneralSettingsModel};
use crate::idle_settings::IdleSettingsModel;
use crate::menu_settings::menu_settings::{MenuSettingsInit, MenuSettingsInput, MenuSettingsModel};
use crate::network_settings::network_settings::{NetworkSettingsInput, NetworkSettingsModel};
use crate::night_light_settings::{NightLightSettingsInit, NightLightSettingsModel};
use crate::notification_settings::{NotificationSettingsInit, NotificationSettingsModel};
use crate::power_settings::PowerSettingsModel;
use crate::profile_settings::ProfileSettingsModel;
use crate::removable_disk_settings::RemovableDiskSettingsModel;
use crate::sound_settings::sound_settings::SoundSettingsModel;
use crate::theme_settings::theme_settings::{
    ThemeSettingsInit, ThemeSettingsInput, ThemeSettingsModel,
};
use crate::user_settings::UserSettingsModel;
use crate::wallpaper_settings::{WallpaperSettingsInit, WallpaperSettingsModel};
use okshell_i18n::t;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};

/// One entry in the sidebar: stack page name, label, icon.
struct Section {
    name: &'static str,
    /// A function, since translations are looked up at runtime.
    label: fn() -> String,
    icon: &'static str,
}

/// Sidebar order. Adding a section here and a page for it in `init` is all it takes.
const SECTIONS: [Section; 17] = [
    Section {
        name: "profiles",
        label: || t!("profiles-page-title"),
        icon: "profiles-symbolic",
    },
    Section {
        name: "general",
        label: || t!("general-page-title"),
        icon: "settings-symbolic",
    },
    Section {
        name: "theme",
        label: || t!("theme-page-title"),
        icon: "palette-symbolic",
    },
    Section {
        name: "wallpaper",
        label: || t!("wallpaper-page-title"),
        icon: "wallpaper-symbolic",
    },
    Section {
        name: "bar",
        label: || t!("bar-page-title"),
        icon: "sidebar-symbolic",
    },
    Section {
        name: "menus",
        label: || t!("menus-page-title"),
        icon: "square-symbolic",
    },
    Section {
        name: "notifications",
        label: || t!("notifications-page-title"),
        icon: "notification-symbolic",
    },
    Section {
        name: "alert_sounds",
        label: || t!("alert-sounds-page-title"),
        icon: "alarm-symbolic",
    },
    Section {
        name: "night_light",
        label: || t!("night-light-page-title"),
        icon: "nightlight-symbolic",
    },
    Section {
        name: "idle",
        label: || t!("idle-page-title"),
        icon: "system-suspend-symbolic",
    },
    Section {
        name: "removable_disks",
        label: || t!("removable-disks-page-title"),
        icon: "usb-symbolic",
    },
    Section {
        name: "network",
        label: || t!("network-page-title"),
        icon: "network-wireless-signal-excellent-symbolic",
    },
    Section {
        name: "bluetooth",
        label: || t!("bluetooth-title"),
        icon: "bluetooth-active-symbolic",
    },
    Section {
        name: "sound",
        label: || t!("sound-settings-title"),
        icon: "audio-volume-high-symbolic",
    },
    Section {
        name: "power",
        label: || t!("power-settings-title"),
        icon: "power-profile-balanced-symbolic",
    },
    Section {
        name: "user",
        label: || t!("user-settings-title"),
        icon: "user-symbolic",
    },
    Section {
        name: ABOUT_SECTION,
        label: || t!("about-page-title"),
        icon: "info-symbolic",
    },
];

/// The page the window opens on. A divider sets it and the ones after it apart
/// from the profiles, which they are all saved in.
const DEFAULT_SECTION: &str = "general";

/// The first section that changes the system rather than OkShell's config.
/// It and the ones after it are listed under their own heading.
const FIRST_SYSTEM_SECTION: &str = "network";

/// Has no settings, so a divider sets it apart from the system sections.
const ABOUT_SECTION: &str = "about";

pub(crate) struct SettingsWindowModel {
    general_settings_controller: Controller<GeneralSettingsModel>,
    profile_settings_controller: Controller<ProfileSettingsModel>,
    wallpaper_settings_controller: Controller<WallpaperSettingsModel>,
    night_light_settings_controller: Controller<NightLightSettingsModel>,
    idle_settings_controller: Controller<IdleSettingsModel>,
    removable_disk_settings_controller: Controller<RemovableDiskSettingsModel>,
    theme_settings_controller: Controller<ThemeSettingsModel>,
    bar_settings_controller: Controller<BarSettingsModel>,
    menu_settings_controller: Controller<MenuSettingsModel>,
    notification_settings_controller: Controller<NotificationSettingsModel>,
    alert_sound_settings_controller: Controller<AlertSoundSettingsModel>,
    network_settings_controller: Controller<NetworkSettingsModel>,
    bluetooth_settings_controller: Controller<BluetoothSettingsModel>,
    sound_settings_controller: Controller<SoundSettingsModel>,
    power_settings_controller: Controller<PowerSettingsModel>,
    user_settings_controller: Controller<UserSettingsModel>,
    about_controller: Controller<AboutModel>,
    /// The sidebar buttons, by section name.
    section_buttons: Vec<(&'static str, gtk::ToggleButton)>,
}

#[derive(Debug)]
pub(crate) enum SettingsWindowInput {
    /// A sidebar item was clicked (including the one already selected).
    SectionClicked(&'static str),
    /// Switch to a section from outside the window.
    ShowSection(&'static str),
}

#[derive(Debug)]
pub(crate) enum SettingsWindowOutput {}

pub(crate) struct SettingsWindowInit {}

#[derive(Debug)]
pub(crate) enum SettingsWindowCommandOutput {}

#[relm4::component(pub)]
impl Component for SettingsWindowModel {
    type CommandOutput = SettingsWindowCommandOutput;
    type Input = SettingsWindowInput;
    type Output = SettingsWindowOutput;
    type Init = SettingsWindowInit;

    view! {
        #[root]
        gtk::Window {
            add_css_class: "settings-window",
            // What Hyprland window rules, `hyprctl clients` and task switchers see.
            set_title: Some("OkShell Settings"),
            set_decorated: true,
            set_resizable: true,
            set_visible: true,
            set_default_size: (800, 700),

            gtk::Box {
                set_orientation: gtk::Orientation::Horizontal,

                gtk::Box {
                    add_css_class: "settings-sidebar",
                    set_orientation: gtk::Orientation::Vertical,
                    set_width_request: 180,
                    set_spacing: 4,
                    set_hexpand: false,

                    gtk::Label {
                        add_css_class: "label-large-bold",
                        set_margin_start: 8,
                        set_margin_bottom: 8,
                        set_margin_end: 8,
                        set_margin_top: 8,
                        set_label: &t!("common-settings"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Separator {},

                    gtk::ScrolledWindow {
                        set_vscrollbar_policy: gtk::PolicyType::Automatic,
                        set_hscrollbar_policy: gtk::PolicyType::Never,
                        set_vexpand: true,

                        // Filled from SECTIONS in init().
                        #[name = "sidebar_buttons"]
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 4,
                        },
                    },
                },

                #[name = "stack"]
                gtk::Stack {
                    add_css_class: "settings-stack",
                    set_transition_type: gtk::StackTransitionType::Crossfade,
                    set_transition_duration: 50,
                    set_hexpand: true,
                    set_vexpand: true,
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut model = SettingsWindowModel {
            general_settings_controller: GeneralSettingsModel::builder()
                .launch(GeneralSettingsInit {})
                .detach(),
            profile_settings_controller: ProfileSettingsModel::builder().launch(()).detach(),
            wallpaper_settings_controller: WallpaperSettingsModel::builder()
                .launch(WallpaperSettingsInit {})
                .detach(),
            night_light_settings_controller: NightLightSettingsModel::builder()
                .launch(NightLightSettingsInit {})
                .detach(),
            idle_settings_controller: IdleSettingsModel::builder().launch(()).detach(),
            removable_disk_settings_controller: RemovableDiskSettingsModel::builder()
                .launch(())
                .detach(),
            theme_settings_controller: ThemeSettingsModel::builder()
                .launch(ThemeSettingsInit {})
                .detach(),
            bar_settings_controller: BarSettingsModel::builder()
                .launch(BarSettingsInit {})
                .detach(),
            menu_settings_controller: MenuSettingsModel::builder()
                .launch(MenuSettingsInit {})
                .detach(),
            notification_settings_controller: NotificationSettingsModel::builder()
                .launch(NotificationSettingsInit {})
                .detach(),
            alert_sound_settings_controller: AlertSoundSettingsModel::builder().launch(()).detach(),
            network_settings_controller: NetworkSettingsModel::builder().launch(()).detach(),
            bluetooth_settings_controller: BluetoothSettingsModel::builder().launch(()).detach(),
            sound_settings_controller: SoundSettingsModel::builder().launch(()).detach(),
            power_settings_controller: PowerSettingsModel::builder().launch(()).detach(),
            user_settings_controller: UserSettingsModel::builder().launch(()).detach(),
            about_controller: AboutModel::builder().launch(()).detach(),
            section_buttons: Vec::new(),
        };

        let widgets = view_output!();

        for section in &SECTIONS {
            widgets.stack.add_titled(
                &model.page(section.name),
                Some(section.name),
                &(section.label)(),
            );
        }

        // The first button is the radio group leader.
        let mut group_leader: Option<gtk::ToggleButton> = None;
        for section in &SECTIONS {
            if [DEFAULT_SECTION, ABOUT_SECTION].contains(&section.name) {
                let divider = gtk::Separator::new(gtk::Orientation::Horizontal);
                divider.set_margin_top(4);
                divider.set_margin_bottom(4);
                widgets.sidebar_buttons.append(&divider);
            }
            if section.name == FIRST_SYSTEM_SECTION {
                let divider = gtk::Separator::new(gtk::Orientation::Horizontal);
                divider.set_margin_top(8);
                widgets.sidebar_buttons.append(&divider);

                let heading = gtk::Label::new(Some(&t!("settings-system-group")));
                heading.set_css_classes(&["label-small", "settings-sidebar-heading"]);
                heading.set_halign(gtk::Align::Start);
                widgets.sidebar_buttons.append(&heading);
            }

            let button = sidebar_button(&(section.label)(), section.icon);
            button.set_group(group_leader.as_ref());
            if section.name == "power" {
                button.set_visible(PowerSettingsModel::has_content());
            }

            let stack = widgets.stack.clone();
            let name = section.name;
            button.connect_toggled(move |b| {
                if b.is_active() {
                    stack.set_visible_child_name(name);
                }
            });
            // `clicked` also fires when the item is already selected, so
            // clicking the current section takes it back to its first page.
            let sender = sender.clone();
            button.connect_clicked(move |_| {
                sender.input(SettingsWindowInput::SectionClicked(name));
            });

            widgets.sidebar_buttons.append(&button);
            model.section_buttons.push((section.name, button.clone()));
            if section.name == DEFAULT_SECTION {
                button.set_active(true);
            }
            group_leader.get_or_insert(button);
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            // Sections with drill-down pages go back to their first page.
            SettingsWindowInput::SectionClicked("bar") => {
                self.bar_settings_controller
                    .emit(BarSettingsInput::ResetNavigation);
            }
            SettingsWindowInput::SectionClicked("menus") => {
                self.menu_settings_controller
                    .emit(MenuSettingsInput::ResetNavigation);
            }
            SettingsWindowInput::SectionClicked("theme") => {
                self.theme_settings_controller
                    .emit(ThemeSettingsInput::ResetNavigation);
            }
            SettingsWindowInput::SectionClicked("network") => {
                self.network_settings_controller
                    .emit(NetworkSettingsInput::ResetNavigation);
            }
            SettingsWindowInput::SectionClicked("bluetooth") => {
                self.bluetooth_settings_controller
                    .emit(BluetoothSettingsInput::ResetNavigation);
            }
            SettingsWindowInput::SectionClicked(_) => {}
            SettingsWindowInput::ShowSection(name) => {
                if let Some((_, button)) = self.section_buttons.iter().find(|(n, _)| *n == name) {
                    // Same as clicking it, so it also goes to the first page.
                    button.emit_clicked();
                }
            }
        }
    }
}

impl SettingsWindowModel {
    /// The page widget for a `SECTIONS` entry.
    fn page(&self, name: &str) -> gtk::Widget {
        match name {
            "general" => self.general_settings_controller.widget().clone().upcast(),
            "profiles" => self.profile_settings_controller.widget().clone().upcast(),
            "theme" => self.theme_settings_controller.widget().clone().upcast(),
            "wallpaper" => self.wallpaper_settings_controller.widget().clone().upcast(),
            "night_light" => self
                .night_light_settings_controller
                .widget()
                .clone()
                .upcast(),
            "idle" => self.idle_settings_controller.widget().clone().upcast(),
            "removable_disks" => self
                .removable_disk_settings_controller
                .widget()
                .clone()
                .upcast(),
            "bar" => self.bar_settings_controller.widget().clone().upcast(),
            "menus" => self.menu_settings_controller.widget().clone().upcast(),
            "notifications" => self
                .notification_settings_controller
                .widget()
                .clone()
                .upcast(),
            "alert_sounds" => self
                .alert_sound_settings_controller
                .widget()
                .clone()
                .upcast(),
            "network" => self.network_settings_controller.widget().clone().upcast(),
            "bluetooth" => self.bluetooth_settings_controller.widget().clone().upcast(),
            "sound" => self.sound_settings_controller.widget().clone().upcast(),
            "power" => self.power_settings_controller.widget().clone().upcast(),
            "user" => self.user_settings_controller.widget().clone().upcast(),
            ABOUT_SECTION => self.about_controller.widget().clone().upcast(),
            other => unreachable!("no settings page for sidebar section {other:?}"),
        }
    }
}

fn sidebar_button(label: &str, icon: &str) -> gtk::ToggleButton {
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    content.append(&gtk::Image::from_icon_name(icon));

    let text = gtk::Label::new(Some(label));
    text.add_css_class("label-medium");
    text.set_halign(gtk::Align::Start);
    text.set_hexpand(true);
    content.append(&text);

    let button = gtk::ToggleButton::new();
    button.add_css_class("sidebar-button");
    button.set_child(Some(&content));
    button
}
