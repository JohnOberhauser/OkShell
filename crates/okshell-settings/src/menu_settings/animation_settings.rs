//! Menu animation settings, opened from the Menus page.

use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::{
    Ease, EaseType, MenuAnimation, MenuAnimationStyle, MenusStoreFields,
};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct AnimationSettingsModel {
    animation: MenuAnimation,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum AnimationSettingsInput {
    Style(MenuAnimationStyle),
    OvershootStrength(u32),
    ContentResize(bool),
    OpenEase(Ease),
    OpenEaseType(EaseType),
    OpenDuration(u32),
    CloseEase(Ease),
    CloseEaseType(EaseType),
    CloseDuration(u32),
    ResizeEase(Ease),
    ResizeEaseType(EaseType),
    ResizeDuration(u32),
    CrossfadeDuration(u32),

    Effect(MenuAnimation),
}

#[relm4::component(pub(crate))]
impl Component for AnimationSettingsModel {
    type CommandOutput = ();
    type Input = AnimationSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::Box {
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 24,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("menus-animation-style-section"),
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
                                set_label: &t!("menus-animation-style"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-style-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&MenuAnimationStyle::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(style_handler)]
                            set_selected: model.animation.style.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::Style(MenuAnimationStyle::from_index(dd.selected())));
                            } @style_handler,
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
                                set_label: &t!("menus-animation-bounce-strength"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-bounce-strength-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 200.0),
                            set_increments: (5.0, 25.0),
                            #[watch]
                            #[block_signal(overshoot_handler)]
                            set_value: model.animation.overshoot_strength as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(AnimationSettingsInput::OvershootStrength(s.value() as u32));
                            } @overshoot_handler,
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
                                set_label: &t!("menus-animation-animate-content-resizing"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-animate-content-resizing-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(content_resize_handler)]
                            set_active: model.animation.animate_content_resize,
                            connect_active_notify[sender] => move |s| {
                                sender.input(AnimationSettingsInput::ContentResize(s.is_active()));
                            } @content_resize_handler,
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("menus-animation-opening-section"),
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
                                set_label: &t!("menus-animation-ease"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-opening-ease-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&Ease::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(open_ease_handler)]
                            set_selected: model.animation.open_ease.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::OpenEase(Ease::from_index(dd.selected())));
                            } @open_ease_handler,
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
                                set_label: &t!("menus-animation-ease-type"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-ease-type-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&EaseType::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(open_ease_type_handler)]
                            set_selected: model.animation.open_ease_type.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::OpenEaseType(EaseType::from_index(dd.selected())));
                            } @open_ease_type_handler,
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
                                set_label: &t!("menus-animation-duration"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("common-in-milliseconds"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 5000.0),
                            set_increments: (10.0, 50.0),
                            #[watch]
                            #[block_signal(open_duration_handler)]
                            set_value: model.animation.open_duration_ms as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(AnimationSettingsInput::OpenDuration(s.value() as u32));
                            } @open_duration_handler,
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("menus-animation-closing-section"),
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
                                set_label: &t!("menus-animation-ease"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-closing-ease-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&Ease::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(close_ease_handler)]
                            set_selected: model.animation.close_ease.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::CloseEase(Ease::from_index(dd.selected())));
                            } @close_ease_handler,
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
                                set_label: &t!("menus-animation-ease-type"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-ease-type-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&EaseType::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(close_ease_type_handler)]
                            set_selected: model.animation.close_ease_type.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::CloseEaseType(EaseType::from_index(dd.selected())));
                            } @close_ease_type_handler,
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
                                set_label: &t!("menus-animation-duration"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("common-in-milliseconds"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 5000.0),
                            set_increments: (10.0, 50.0),
                            #[watch]
                            #[block_signal(close_duration_handler)]
                            set_value: model.animation.close_duration_ms as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(AnimationSettingsInput::CloseDuration(s.value() as u32));
                            } @close_duration_handler,
                        },
                    },
                },
            },

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 8,

                gtk::Label {
                    set_css_classes: &["label-large-bold", "settings-section-title"],
                    set_label: &t!("menus-animation-resizing-section"),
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
                                set_label: &t!("menus-animation-ease"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-resizing-ease-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&Ease::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(resize_ease_handler)]
                            set_selected: model.animation.resize_ease.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::ResizeEase(Ease::from_index(dd.selected())));
                            } @resize_ease_handler,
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
                                set_label: &t!("menus-animation-ease-type"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-ease-type-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::DropDown {
                            set_width_request: 200,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&EaseType::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(resize_ease_type_handler)]
                            set_selected: model.animation.resize_ease_type.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(AnimationSettingsInput::ResizeEaseType(EaseType::from_index(dd.selected())));
                            } @resize_ease_type_handler,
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
                                set_label: &t!("menus-animation-duration"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("common-in-milliseconds"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 5000.0),
                            set_increments: (10.0, 50.0),
                            #[watch]
                            #[block_signal(resize_duration_handler)]
                            set_value: model.animation.resize_duration_ms as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(AnimationSettingsInput::ResizeDuration(s.value() as u32));
                            } @resize_duration_handler,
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
                                set_label: &t!("menus-animation-crossfade-duration"),
                                set_halign: gtk::Align::Start,
                            },
                            gtk::Label {
                                set_css_classes: &["label-small", "settings-row-subtitle"],
                                set_label: &t!("menus-animation-crossfade-duration-description"),
                                set_halign: gtk::Align::Start,
                                set_xalign: 0.0,
                                set_wrap: true,
                                set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                            },
                        },

                        gtk::SpinButton {
                            set_valign: gtk::Align::Center,
                            set_range: (0.0, 5000.0),
                            set_increments: (10.0, 50.0),
                            #[watch]
                            #[block_signal(crossfade_handler)]
                            set_value: model.animation.crossfade_duration_ms as f64,
                            connect_value_changed[sender] => move |s| {
                                sender.input(AnimationSettingsInput::CrossfadeDuration(s.value() as u32));
                            } @crossfade_handler,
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
            let animation = config_manager().config().menus().animation().get();
            s.input(AnimationSettingsInput::Effect(animation));
        });

        let model = AnimationSettingsModel {
            animation: config_manager()
                .config()
                .menus()
                .animation()
                .get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        let a = &mut self.animation;
        match message {
            AnimationSettingsInput::Effect(animation) => {
                *a = animation;
                return;
            }
            AnimationSettingsInput::Style(v) => a.style = v,
            AnimationSettingsInput::OvershootStrength(v) => a.overshoot_strength = v,
            AnimationSettingsInput::ContentResize(v) => a.animate_content_resize = v,
            AnimationSettingsInput::OpenEase(v) => a.open_ease = v,
            AnimationSettingsInput::OpenEaseType(v) => a.open_ease_type = v,
            AnimationSettingsInput::OpenDuration(v) => a.open_duration_ms = v,
            AnimationSettingsInput::CloseEase(v) => a.close_ease = v,
            AnimationSettingsInput::CloseEaseType(v) => a.close_ease_type = v,
            AnimationSettingsInput::CloseDuration(v) => a.close_duration_ms = v,
            AnimationSettingsInput::ResizeEase(v) => a.resize_ease = v,
            AnimationSettingsInput::ResizeEaseType(v) => a.resize_ease_type = v,
            AnimationSettingsInput::ResizeDuration(v) => a.resize_duration_ms = v,
            AnimationSettingsInput::CrossfadeDuration(v) => a.crossfade_duration_ms = v,
        }

        let animation = self.animation;
        config_manager().update_config(move |config| {
            config.menus.animation = animation;
        });
    }
}
