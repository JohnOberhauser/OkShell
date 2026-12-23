use crate::menu_settings::animation_settings::AnimationSettingsModel;
use crate::menu_settings::menu_page::{MenuKind, MenuPageInit, MenuPageModel};
use crate::settings_navigator::SettingsNavigator;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::{MenusStoreFields, VerticalMenuExpansion};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct MenuSettingsModel {
    navigator: SettingsNavigator,
    left_expansion: VerticalMenuExpansion,
    right_expansion: VerticalMenuExpansion,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum MenuSettingsInput {
    OpenMenu(MenuKind),
    OpenAnimation,
    /// Back to this section's first page (sidebar item clicked).
    ResetNavigation,
    LeftExpansionChanged(VerticalMenuExpansion),
    RightExpansionChanged(VerticalMenuExpansion),

    LeftExpansionEffect(VerticalMenuExpansion),
    RightExpansionEffect(VerticalMenuExpansion),
}

#[derive(Debug)]
pub(crate) enum MenuSettingsOutput {}

pub(crate) struct MenuSettingsInit {}

#[derive(Debug)]
pub(crate) enum MenuSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for MenuSettingsModel {
    type CommandOutput = MenuSettingsCommandOutput;
    type Input = MenuSettingsInput;
    type Output = MenuSettingsOutput;
    type Init = MenuSettingsInit;

    view! {
        #[root]
        gtk::Box {
            set_hexpand: true,
            set_vexpand: true,

            // Built here, then moved into the navigator as its root page in init().
            #[name = "root_page"]
            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 24,

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::QuickSettings));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::QuickSettings.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Clock));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Clock.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Clipboard));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Clipboard.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Screenshot));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Screenshot.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Notifications));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Notifications.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::AppLauncher));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::AppLauncher.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Wallpaper));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Wallpaper.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Network));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Network.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Bluetooth));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Bluetooth.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::AudioOutput));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::AudioOutput.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::AudioInput));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::AudioInput.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Battery));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Battery.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::SystemInfo));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::SystemInfo.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Media));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Media.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenMenu(MenuKind::Screenshare));
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &MenuKind::Screenshare.title(),
                                        set_halign: gtk::Align::Start,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("menus-expansion-section"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("menus-left-menu"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("menus-left-menu-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&VerticalMenuExpansion::display_names().into_iter().collect::<gtk::StringList>()),
                                #[watch]
                                #[block_signal(left_expansion_handler)]
                                set_selected: model.left_expansion.to_index(),
                                connect_selected_notify[sender] => move |dd| {
                                    sender.input(MenuSettingsInput::LeftExpansionChanged(VerticalMenuExpansion::from_index(dd.selected())));
                                } @left_expansion_handler,
                            },
                        },

                        gtk::Box {
                            add_css_class: "settings-row",
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-medium", "settings-row-title"],
                                    set_label: &t!("menus-right-menu"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("menus-right-menu-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::DropDown {
                                set_width_request: 200,
                                set_valign: gtk::Align::Center,
                                set_model: Some(&VerticalMenuExpansion::display_names().into_iter().collect::<gtk::StringList>()),
                                #[watch]
                                #[block_signal(right_expansion_handler)]
                                set_selected: model.right_expansion.to_index(),
                                connect_selected_notify[sender] => move |dd| {
                                    sender.input(MenuSettingsInput::RightExpansionChanged(VerticalMenuExpansion::from_index(dd.selected())));
                                } @right_expansion_handler,
                            },
                        },
                    },
                },

                gtk::Box {
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 8,

                    gtk::Label {
                        set_css_classes: &["label-large-bold", "settings-section-title"],
                        set_label: &t!("menus-animation-section"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        add_css_class: "settings-group",
                        set_orientation: gtk::Orientation::Vertical,

                        gtk::Button {
                            set_css_classes: &["settings-row", "settings-nav-row"],
                            connect_clicked[sender] => move |_| {
                                sender.input(MenuSettingsInput::OpenAnimation);
                            },

                            gtk::Box {
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("menus-animation"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("menus-animation-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Image {
                                    set_icon_name: Some("menu-right-symbolic"),
                                    set_valign: gtk::Align::Center,
                                },
                            },
                        },
                    },
                },
            },
        }
    }

    fn init(
        _params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut effects = EffectScope::new();

        let s = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .menus()
                .left_menu_expansion_type()
                .get();
            s.input(MenuSettingsInput::LeftExpansionEffect(value));
        });

        let s = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .menus()
                .right_menu_expansion_type()
                .get();
            s.input(MenuSettingsInput::RightExpansionEffect(value));
        });

        let model = MenuSettingsModel {
            navigator: SettingsNavigator::new(),
            left_expansion: config_manager()
                .config()
                .menus()
                .left_menu_expansion_type()
                .get_untracked(),
            right_expansion: config_manager()
                .config()
                .menus()
                .right_menu_expansion_type()
                .get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        root.remove(&widgets.root_page);
        model
            .navigator
            .push_root(&t!("menus-page-title"), &widgets.root_page);
        root.append(&model.navigator.widget());

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            MenuSettingsInput::OpenMenu(kind) => {
                let page = MenuPageModel::builder()
                    .launch(MenuPageInit {
                        kind,
                        navigator: self.navigator.clone(),
                    })
                    .detach();
                self.navigator.push_controller(
                    &kind.page_title(),
                    Some(&t!("menus-page-title")),
                    page,
                );
            }
            MenuSettingsInput::ResetNavigation => {
                self.navigator.pop_to_root();
            }
            MenuSettingsInput::OpenAnimation => {
                let page = AnimationSettingsModel::builder().launch(()).detach();
                self.navigator.push_controller(
                    &t!("menus-animation-page-title"),
                    Some(&t!("menus-page-title")),
                    page,
                );
            }
            MenuSettingsInput::LeftExpansionChanged(expansion) => {
                self.left_expansion = expansion.clone();
                config_manager().update_config(|config| {
                    config.menus.left_menu_expansion_type = expansion;
                });
            }
            MenuSettingsInput::RightExpansionChanged(expansion) => {
                self.right_expansion = expansion.clone();
                config_manager().update_config(|config| {
                    config.menus.right_menu_expansion_type = expansion;
                });
            }
            MenuSettingsInput::LeftExpansionEffect(expansion) => {
                self.left_expansion = expansion;
            }
            MenuSettingsInput::RightExpansionEffect(expansion) => {
                self.right_expansion = expansion;
            }
        }
    }
}
