//! Removable disks page: what happens when disks are plugged in and removed.

use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::removable_disks::RemovableDisks;
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};

pub(crate) struct RemovableDiskSettingsModel {
    disks: RemovableDisks,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum RemovableDiskSettingsInput {
    Toggled(RemovableDiskOption, bool),
    DisksEffect(RemovableDisks),
}

/// Which switch was flipped.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RemovableDiskOption {
    Automount,
    NotifyAdded,
    NotifyMounted,
    NotifyUnmounted,
}

#[relm4::component(pub)]
impl Component for RemovableDiskSettingsModel {
    type CommandOutput = ();
    type Input = RemovableDiskSettingsInput;
    type Output = ();
    type Init = ();

    view! {
        #[root]
        gtk::ScrolledWindow {
            set_vscrollbar_policy: gtk::PolicyType::Automatic,
            set_hscrollbar_policy: gtk::PolicyType::Never,
            set_propagate_natural_height: false,
            set_propagate_natural_width: false,
            set_hexpand: true,
            set_vexpand: true,

            SettingsClamp::new(720) {
                set_hexpand: true,

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "settings-page",
                    set_orientation: gtk::Orientation::Vertical,
                    set_spacing: 24,

                    gtk::Label {
                        set_css_classes: &["label-xl-bold", "settings-page-title"],
                        set_label: &t!("removable-disks-page-title"),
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
                                    set_label: &t!("removable-disks-automount"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("removable-disks-automount-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(automount_handler)]
                                set_active: model.disks.automount,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(RemovableDiskSettingsInput::Toggled(RemovableDiskOption::Automount, enabled));
                                    glib::Propagation::Proceed
                                } @automount_handler,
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
                                    set_label: &t!("removable-disks-notify-added"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("removable-disks-notify-added-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(notify_added_handler)]
                                set_active: model.disks.notify_on_added,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(RemovableDiskSettingsInput::Toggled(RemovableDiskOption::NotifyAdded, enabled));
                                    glib::Propagation::Proceed
                                } @notify_added_handler,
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
                                    set_label: &t!("removable-disks-notify-mounted"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("removable-disks-notify-mounted-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(notify_mounted_handler)]
                                set_active: model.disks.notify_on_mounted,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(RemovableDiskSettingsInput::Toggled(RemovableDiskOption::NotifyMounted, enabled));
                                    glib::Propagation::Proceed
                                } @notify_mounted_handler,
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
                                    set_label: &t!("removable-disks-notify-unmounted"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("removable-disks-notify-unmounted-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(notify_unmounted_handler)]
                                set_active: model.disks.notify_on_unmounted,
                                connect_state_set[sender] => move |_, enabled| {
                                    sender.input(RemovableDiskSettingsInput::Toggled(RemovableDiskOption::NotifyUnmounted, enabled));
                                    glib::Propagation::Proceed
                                } @notify_unmounted_handler,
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
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let disks = config_manager().config().removable_disks().get();
            sender_clone.input(RemovableDiskSettingsInput::DisksEffect(disks));
        });

        let model = RemovableDiskSettingsModel {
            disks: config_manager().config().removable_disks().get_untracked(),
            _effects: effects,
        };
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            RemovableDiskSettingsInput::Toggled(option, enabled) => {
                config_manager().update_config(|config| {
                    let disks = &mut config.removable_disks;
                    let field = match option {
                        RemovableDiskOption::Automount => &mut disks.automount,
                        RemovableDiskOption::NotifyAdded => &mut disks.notify_on_added,
                        RemovableDiskOption::NotifyMounted => &mut disks.notify_on_mounted,
                        RemovableDiskOption::NotifyUnmounted => &mut disks.notify_on_unmounted,
                    };
                    *field = enabled;
                });
            }
            RemovableDiskSettingsInput::DisksEffect(disks) => self.disks = disks,
        }
    }
}
