use crate::settings_clamp::SettingsClamp;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::text_entry_dialog::{
    TextEntryDialogInit, TextEntryDialogModel, TextEntryDialogOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::notifications::{NotificationPosition, NotificationsStoreFields};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::glib;
use relm4::gtk::prelude::{BoxExt, ButtonExt, CastNone, OrientableExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, Controller, gtk};

pub(crate) struct NotificationSettingsModel {
    position: NotificationPosition,
    window_margins: i32,
    max_popups: u32,
    apply_theme_filter: bool,
    blocked_apps: Vec<String>,
    add_filter_dialog: Option<Controller<TextEntryDialogModel>>,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum NotificationSettingsInput {
    PositionChanged(NotificationPosition),
    WindowMarginChanged(i32),
    MaxPopupsChanged(u32),
    ThemeFilterChanged(bool),
    AddFilterClicked,
    FilterChosen(String),
    RemoveFilterClicked(String),
    DialogCanceled,
    PositionEffect(NotificationPosition),
    WindowMarginEffect(i32),
    MaxPopupsEffect(u32),
    ThemeFilterEffect(bool),
    BlockedAppsEffect(Vec<String>),
}

#[derive(Debug)]
pub(crate) enum NotificationSettingsOutput {}

pub(crate) struct NotificationSettingsInit {}

#[derive(Debug)]
pub(crate) enum NotificationSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for NotificationSettingsModel {
    type CommandOutput = NotificationSettingsCommandOutput;
    type Input = NotificationSettingsInput;
    type Output = NotificationSettingsOutput;
    type Init = NotificationSettingsInit;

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
                        set_label: &t!("notifications-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("notifications-popups-section"),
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
                                        set_label: &t!("notifications-position"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("notifications-position-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&NotificationPosition::display_names().into_iter().collect::<gtk::StringList>()),
                                    #[watch]
                                    #[block_signal(position_handler)]
                                    set_selected: model.position.to_index(),
                                    connect_selected_notify[sender] => move |dd| {
                                        sender.input(NotificationSettingsInput::PositionChanged(NotificationPosition::from_index(dd.selected())));
                                    } @position_handler,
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
                                        set_label: &t!("notifications-margin"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("notifications-margin-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (0.0, 1000.0),
                                    set_increments: (1.0, 10.0),
                                    #[watch]
                                    #[block_signal(window_margin_handler)]
                                    set_value: model.window_margins as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(NotificationSettingsInput::WindowMarginChanged(s.value() as i32));
                                    } @window_margin_handler,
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
                                        set_label: &t!("notifications-max-popups"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("notifications-max-popups-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (1.0, 20.0),
                                    set_increments: (1.0, 5.0),
                                    #[watch]
                                    #[block_signal(max_popups_handler)]
                                    set_value: model.max_popups as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(NotificationSettingsInput::MaxPopupsChanged(s.value() as u32));
                                    } @max_popups_handler,
                                },
                            },
                        },
                    },

                    // ── Icons ───────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("notifications-icons-section"),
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
                                        set_label: &t!("notifications-theme-filter"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("notifications-theme-filter-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(theme_filter_handler)]
                                    set_active: model.apply_theme_filter,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(NotificationSettingsInput::ThemeFilterChanged(enabled));
                                        glib::Propagation::Proceed
                                    } @theme_filter_handler,
                                },
                            },
                        },
                    },

                    // ── Filters ─────────────────────────────────────────
                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_spacing: 16,

                            gtk::Box {
                                set_orientation: gtk::Orientation::Vertical,
                                set_hexpand: true,
                                set_valign: gtk::Align::Center,

                                gtk::Label {
                                    set_css_classes: &["label-large-bold", "settings-section-title"],
                                    set_label: &t!("notifications-blocked-apps-section"),
                                    set_halign: gtk::Align::Start,
                                },
                                gtk::Label {
                                    set_css_classes: &["label-small", "settings-row-subtitle"],
                                    set_label: &t!("notifications-blocked-apps-description"),
                                    set_halign: gtk::Align::Start,
                                    set_xalign: 0.0,
                                    set_wrap: true,
                                    set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                },
                            },

                            gtk::Button {
                                set_css_classes: &["label-medium", "ok-button-primary"],
                                set_label: &t!("common-add"),
                                set_valign: gtk::Align::Center,
                                connect_clicked[sender] => move |_| {
                                    sender.input(NotificationSettingsInput::AddFilterClicked);
                                },
                            },
                        },

                        #[name = "filter_list"]
                        gtk::Box {
                            add_css_class: "settings-group",
                            set_orientation: gtk::Orientation::Vertical,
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
            let config = config_manager().config();
            let value = config.notifications().notification_position().get();
            sender_clone.input(NotificationSettingsInput::PositionEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .notifications()
                .popup_window_margins()
                .get();
            sender_clone.input(NotificationSettingsInput::WindowMarginEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().notifications().max_popups().get();
            sender_clone.input(NotificationSettingsInput::MaxPopupsEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .notifications()
                .apply_theme_filter()
                .get();
            sender_clone.input(NotificationSettingsInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .notifications()
                .blocked_apps()
                .get();
            sender_clone.input(NotificationSettingsInput::BlockedAppsEffect(value));
        });

        let model = NotificationSettingsModel {
            position: config_manager()
                .config()
                .notifications()
                .notification_position()
                .get_untracked(),
            window_margins: config_manager()
                .config()
                .notifications()
                .popup_window_margins()
                .get_untracked(),
            max_popups: config_manager()
                .config()
                .notifications()
                .max_popups()
                .get_untracked(),
            apply_theme_filter: config_manager()
                .config()
                .notifications()
                .apply_theme_filter()
                .get_untracked(),
            blocked_apps: config_manager()
                .config()
                .notifications()
                .blocked_apps()
                .get_untracked(),
            add_filter_dialog: None,
            _effects: effects,
        };

        let widgets = view_output!();

        model.rebuild_filter_rows(&widgets.filter_list, &sender);

        if let Some(viewport) = root.child().and_downcast::<gtk::Viewport>() {
            viewport.set_scroll_to_focus(false);
        }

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
            NotificationSettingsInput::PositionChanged(position) => {
                self.position = position.clone();
                config_manager().update_config(|config| {
                    config.notifications.notification_position = position;
                });
            }
            NotificationSettingsInput::WindowMarginChanged(margin) => {
                self.window_margins = margin;
                config_manager().update_config(|config| {
                    config.notifications.popup_window_margins = margin;
                });
            }
            NotificationSettingsInput::MaxPopupsChanged(max) => {
                self.max_popups = max;
                config_manager().update_config(|config| {
                    config.notifications.max_popups = max;
                });
            }
            NotificationSettingsInput::ThemeFilterChanged(apply) => {
                self.apply_theme_filter = apply;
                config_manager().update_config(|config| {
                    config.notifications.apply_theme_filter = apply;
                });
            }
            NotificationSettingsInput::AddFilterClicked => {
                let dialog = TextEntryDialogModel::builder()
                    .launch(TextEntryDialogInit {
                        message: t!("notifications-block-dialog-message"),
                        negative_label: t!("common-cancel"),
                        positive_label: t!("common-add"),
                        entry_placeholder: t!("notifications-block-dialog-placeholder"),
                        entry2_placeholder: String::new(),
                        show_second_entry: false,
                    })
                    .forward(sender.input_sender(), |msg| match msg {
                        TextEntryDialogOutput::PositiveSelected(pattern, _) => {
                            NotificationSettingsInput::FilterChosen(pattern)
                        }
                        TextEntryDialogOutput::NegativeSelected => {
                            NotificationSettingsInput::DialogCanceled
                        }
                    });

                self.add_filter_dialog = Some(dialog);
            }
            NotificationSettingsInput::FilterChosen(pattern) => {
                let pattern = pattern.trim().to_string();
                if !pattern.is_empty() && !self.blocked_apps.contains(&pattern) {
                    config_manager().update_config(|config| {
                        config.notifications.blocked_apps.push(pattern);
                    });
                }
            }
            NotificationSettingsInput::RemoveFilterClicked(pattern) => {
                config_manager().update_config(|config| {
                    config.notifications.blocked_apps.retain(|p| p != &pattern);
                });
            }
            NotificationSettingsInput::DialogCanceled => {}
            NotificationSettingsInput::PositionEffect(position) => {
                self.position = position;
            }
            NotificationSettingsInput::WindowMarginEffect(margin) => {
                self.window_margins = margin;
            }
            NotificationSettingsInput::MaxPopupsEffect(max) => {
                self.max_popups = max;
            }
            NotificationSettingsInput::ThemeFilterEffect(apply) => {
                self.apply_theme_filter = apply;
            }
            NotificationSettingsInput::BlockedAppsEffect(patterns) => {
                self.blocked_apps = patterns;
                self.rebuild_filter_rows(&widgets.filter_list, &sender);
            }
        }

        self.update_view(widgets, sender);
    }
}

impl NotificationSettingsModel {
    fn rebuild_filter_rows(&self, list: &gtk::Box, sender: &ComponentSender<Self>) {
        while let Some(child) = list.first_child() {
            list.remove(&child);
        }

        if self.blocked_apps.is_empty() {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
            row.add_css_class("settings-row");
            let label = gtk::Label::new(Some(&t!("notifications-no-apps-blocked")));
            label.set_css_classes(&["label-small", "settings-row-subtitle"]);
            label.set_halign(gtk::Align::Start);
            row.append(&label);
            list.append(&row);
            return;
        }

        for pattern in &self.blocked_apps {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
            row.add_css_class("settings-row");

            let title = gtk::Label::new(Some(pattern));
            title.set_css_classes(&["label-medium", "settings-row-title"]);
            title.set_halign(gtk::Align::Start);
            title.set_hexpand(true);
            title.set_valign(gtk::Align::Center);
            title.set_ellipsize(gtk::pango::EllipsizeMode::End);
            row.append(&title);

            let remove = gtk::Button::with_label(&t!("common-remove"));
            remove.set_css_classes(&["label-medium", "ok-button-surface-container-low"]);
            remove.set_valign(gtk::Align::Center);
            let s = sender.clone();
            let p = pattern.clone();
            remove.connect_clicked(move |_| {
                s.input(NotificationSettingsInput::RemoveFilterClicked(p.clone()));
            });
            row.append(&remove);

            list.append(&row);
        }
    }
}
