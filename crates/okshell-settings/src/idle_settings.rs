use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::idle::{IDLE_MINUTES_MAX, IDLE_MINUTES_MIN, Idle};
use okshell_i18n::t;
use okshell_idle::manager::watch_conflict;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, CastNone, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

#[derive(Debug)]
pub(crate) struct IdleSettingsModel {
    config: Idle,
    /// Whether another program is managing idle as well.
    conflict: bool,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum IdleSettingsInput {
    EnabledChanged(bool),
    LockEnabledChanged(bool),
    LockMinutesChanged(u32),
    SuspendEnabledChanged(bool),
    SuspendMinutesChanged(u32),

    ConfigEffect(Idle),
}

#[derive(Debug)]
pub(crate) enum IdleSettingsCommandOutput {
    ConflictChanged(bool),
}

#[relm4::component(pub)]
impl Component for IdleSettingsModel {
    type CommandOutput = IdleSettingsCommandOutput;
    type Input = IdleSettingsInput;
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
                        set_label: &t!("idle-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Label {
                        add_css_class: "label-medium",
                        set_label: &t!("idle-conflict"),
                        set_halign: gtk::Align::Start,
                        set_xalign: 0.0,
                        set_wrap: true,
                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        #[watch]
                        set_visible: model.conflict,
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
                                    set_label: &t!("idle-enabled"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("idle-enabled-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Switch {
                                set_valign: gtk::Align::Center,
                                #[watch]
                                #[block_signal(enabled_handler)]
                                set_active: model.config.enabled,
                                connect_state_set[sender] => move |_, on| {
                                    sender.input(IdleSettingsInput::EnabledChanged(on));
                                    glib::Propagation::Proceed
                                } @enabled_handler,
                            },
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,
                        #[watch]
                        set_sensitive: model.config.enabled,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("idle-when-idle-section"),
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
                                        set_label: &t!("idle-lock"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("idle-lock-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(lock_enabled_handler)]
                                    set_active: model.config.lock_enabled,
                                    connect_state_set[sender] => move |_, on| {
                                        sender.input(IdleSettingsInput::LockEnabledChanged(on));
                                        glib::Propagation::Proceed
                                    } @lock_enabled_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.config.lock_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("idle-lock-after"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("idle-lock-after-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (IDLE_MINUTES_MIN as f64, IDLE_MINUTES_MAX as f64),
                                    set_increments: (1.0, 5.0),
                                    #[watch]
                                    #[block_signal(lock_minutes_handler)]
                                    set_value: model.config.lock_minutes as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(IdleSettingsInput::LockMinutesChanged(s.value() as u32));
                                    } @lock_minutes_handler,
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
                                        set_label: &t!("idle-suspend"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("idle-suspend-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(suspend_enabled_handler)]
                                    set_active: model.config.suspend_enabled,
                                    connect_state_set[sender] => move |_, on| {
                                        sender.input(IdleSettingsInput::SuspendEnabledChanged(on));
                                        glib::Propagation::Proceed
                                    } @suspend_enabled_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.config.suspend_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("idle-suspend-after"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("idle-suspend-after-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (IDLE_MINUTES_MIN as f64, IDLE_MINUTES_MAX as f64),
                                    set_increments: (1.0, 5.0),
                                    #[watch]
                                    #[block_signal(suspend_minutes_handler)]
                                    set_value: model.config.suspend_minutes as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(IdleSettingsInput::SuspendMinutesChanged(s.value() as u32));
                                    } @suspend_minutes_handler,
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
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config().idle().get();
            sender_clone.input(IdleSettingsInput::ConfigEffect(config));
        });

        let mut conflict = watch_conflict();
        let model = IdleSettingsModel {
            config: config_manager().config().idle().get_untracked(),
            conflict: *conflict.borrow_and_update(),
            _effects: effects,
        };

        sender.command(move |out, shutdown| {
            shutdown
                .register(async move {
                    while conflict.changed().await.is_ok() {
                        let value = *conflict.borrow_and_update();
                        if out
                            .send(IdleSettingsCommandOutput::ConflictChanged(value))
                            .is_err()
                        {
                            break;
                        }
                    }
                })
                .drop_on_shutdown()
        });

        let widgets = view_output!();

        if let Some(viewport) = root.child().and_downcast::<gtk::Viewport>() {
            viewport.set_scroll_to_focus(false);
        }

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            IdleSettingsInput::EnabledChanged(on) => {
                config_manager().update_config(|config| config.idle.enabled = on);
            }
            IdleSettingsInput::LockEnabledChanged(on) => {
                config_manager().update_config(|config| config.idle.lock_enabled = on);
            }
            IdleSettingsInput::LockMinutesChanged(minutes) => {
                config_manager().update_config(|config| config.idle.lock_minutes = minutes);
            }
            IdleSettingsInput::SuspendEnabledChanged(on) => {
                config_manager().update_config(|config| config.idle.suspend_enabled = on);
            }
            IdleSettingsInput::SuspendMinutesChanged(minutes) => {
                config_manager().update_config(|config| config.idle.suspend_minutes = minutes);
            }
            IdleSettingsInput::ConfigEffect(config) => self.config = config,
        }
    }

    fn update_cmd(
        &mut self,
        message: Self::CommandOutput,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            IdleSettingsCommandOutput::ConflictChanged(conflict) => self.conflict = conflict,
        }
    }
}
