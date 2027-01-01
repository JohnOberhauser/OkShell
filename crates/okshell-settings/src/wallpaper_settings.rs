use crate::settings_clamp::SettingsClamp;
use okshell_cache::wallpaper::set_wallpaper;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::wallpaper_grid::{
    WallpaperGridInit, WallpaperGridInput, WallpaperGridModel, WallpaperGridOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::ThemeFilterStrength;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::wallpaper::{ContentFit, CycleOrder, CycleUnit, WallpaperStoreFields};
use okshell_i18n::t;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::{
    BoxExt, ButtonExt, CastNone, EditableExt, EntryExt, FileExt, OrientableExt, WidgetExt,
};
use relm4::gtk::{gio, glib};
use relm4::{Component, ComponentController, ComponentParts, ComponentSender, Controller, gtk};
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct WallpaperSettingsModel {
    grid: Controller<WallpaperGridModel>,
    wallpaper_directory: String,
    content_fit: ContentFit,
    apply_theme_filter: bool,
    filter_strength: f64,
    cycle_enabled: bool,
    cycle_interval: u32,
    cycle_unit: CycleUnit,
    cycle_order: CycleOrder,
    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum WallpaperSettingsInput {
    WallpaperClicked(PathBuf),
    SearchChanged(String),
    ClearSearch,
    ChangeWallpaperDirectoryClicked,
    ContentFitChanged(ContentFit),
    ThemeFilterChanged(bool),
    FilterStrengthChanged(f64),
    CycleEnabledChanged(bool),
    CycleIntervalChanged(u32),
    CycleUnitChanged(CycleUnit),
    CycleOrderChanged(CycleOrder),

    WallpaperDirectoryEffect(String),
    ContentFitEffect(ContentFit),
    ThemeFilterEffect(bool),
    FilterStrengthEffect(f64),
    CycleEnabledEffect(bool),
    CycleIntervalEffect(u32),
    CycleUnitEffect(CycleUnit),
    CycleOrderEffect(CycleOrder),
}

#[derive(Debug)]
pub(crate) enum WallpaperSettingsOutput {}

pub(crate) struct WallpaperSettingsInit {}

#[derive(Debug)]
pub(crate) enum WallpaperSettingsCommandOutput {}

#[relm4::component(pub)]
impl Component for WallpaperSettingsModel {
    type CommandOutput = WallpaperSettingsCommandOutput;
    type Input = WallpaperSettingsInput;
    type Output = WallpaperSettingsOutput;
    type Init = WallpaperSettingsInit;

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
                        set_label: &t!("wallpaper-page-title"),
                        set_halign: gtk::Align::Start,
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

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
                                        set_label: &t!("wallpaper-folder"),
                                        set_halign: gtk::Align::Start,
                                    },

                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_ellipsize: gtk::pango::EllipsizeMode::Middle,
                                        #[watch]
                                        set_label: &model.directory_label(),
                                        #[watch]
                                        set_tooltip_text: Some(&model.directory_label()),
                                    },
                                },

                                gtk::Button {
                                    set_css_classes: &["label-medium", "ok-button-surface-container-low"],
                                    set_label: &t!("common-change"),
                                    set_valign: gtk::Align::Center,
                                    connect_clicked[sender] => move |_| {
                                        sender.input(WallpaperSettingsInput::ChangeWallpaperDirectoryClicked);
                                    },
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
                                        set_label: &t!("wallpaper-content-fit"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("wallpaper-content-fit-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&ContentFit::display_names().into_iter().collect::<gtk::StringList>()),
                                    #[watch]
                                    #[block_signal(content_fit_handler)]
                                    set_selected: model.content_fit.to_index(),
                                    connect_selected_notify[sender] => move |dd| {
                                        sender.input(WallpaperSettingsInput::ContentFitChanged(ContentFit::from_index(dd.selected())));
                                    } @content_fit_handler,
                                },
                            },
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("wallpaper-wallpapers-section"),
                            set_halign: gtk::Align::Start,
                        },

                        #[name = "search_entry"]
                        gtk::Entry {
                            add_css_class: "ok-entry-with-border",
                            set_placeholder_text: Some(&t!("wallpaper-search-placeholder")),
                            set_hexpand: true,
                            connect_changed[sender] => move |entry| {
                                sender.input(WallpaperSettingsInput::SearchChanged(entry.text().to_string()));
                            },
                            set_icon_from_icon_name: (
                                gtk::EntryIconPosition::Secondary,
                                Some("close-symbolic")
                            ),
                            set_icon_activatable: (gtk::EntryIconPosition::Secondary, true),
                            connect_icon_press[sender] => move |_, pos| {
                                if pos == gtk::EntryIconPosition::Secondary {
                                    sender.input(WallpaperSettingsInput::ClearSearch);
                                }
                            },
                        },

                        model.grid.widget().clone() {},
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("wallpaper-cycle-section"),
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
                                        set_label: &t!("wallpaper-cycle"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("wallpaper-cycle-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(cycle_enabled_handler)]
                                    set_active: model.cycle_enabled,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(WallpaperSettingsInput::CycleEnabledChanged(enabled));
                                        glib::Propagation::Proceed
                                    } @cycle_enabled_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.cycle_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("wallpaper-cycle-interval"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("wallpaper-cycle-interval-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_increments: (1.0, 10.0),
                                    set_digits: 0,
                                    #[watch]
                                    #[block_signal(cycle_interval_handler)]
                                    set_range: (model.cycle_unit.min_interval() as f64, 999.0),
                                    #[watch]
                                    #[block_signal(cycle_interval_handler)]
                                    set_value: model.cycle_interval as f64,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(WallpaperSettingsInput::CycleIntervalChanged(s.value() as u32));
                                    } @cycle_interval_handler,
                                },

                                gtk::DropDown {
                                    set_width_request: 120,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&CycleUnit::display_names().into_iter().collect::<gtk::StringList>()),
                                    #[watch]
                                    #[block_signal(cycle_unit_handler)]
                                    set_selected: model.cycle_unit.to_index(),
                                    connect_selected_notify[sender] => move |dd| {
                                        sender.input(WallpaperSettingsInput::CycleUnitChanged(CycleUnit::from_index(dd.selected())));
                                    } @cycle_unit_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.cycle_enabled,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("wallpaper-cycle-order"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("wallpaper-cycle-order-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::DropDown {
                                    set_width_request: 200,
                                    set_valign: gtk::Align::Center,
                                    set_model: Some(&CycleOrder::display_names().into_iter().collect::<gtk::StringList>()),
                                    #[watch]
                                    #[block_signal(cycle_order_handler)]
                                    set_selected: model.cycle_order.to_index(),
                                    connect_selected_notify[sender] => move |dd| {
                                        sender.input(WallpaperSettingsInput::CycleOrderChanged(CycleOrder::from_index(dd.selected())));
                                    } @cycle_order_handler,
                                },
                            },
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_spacing: 8,

                        gtk::Label {
                            set_css_classes: &["label-large-bold", "settings-section-title"],
                            set_label: &t!("wallpaper-theme-filter-section"),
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
                                        set_label: &t!("wallpaper-theme-filter"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("wallpaper-theme-filter-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::Switch {
                                    set_valign: gtk::Align::Center,
                                    #[watch]
                                    #[block_signal(apply_theme_filter_handler)]
                                    set_active: model.apply_theme_filter,
                                    connect_state_set[sender] => move |_, enabled| {
                                        sender.input(WallpaperSettingsInput::ThemeFilterChanged(enabled));
                                        glib::Propagation::Proceed
                                    } @apply_theme_filter_handler,
                                },
                            },

                            gtk::Box {
                                add_css_class: "settings-row",
                                set_orientation: gtk::Orientation::Horizontal,
                                set_spacing: 16,
                                #[watch]
                                set_sensitive: model.apply_theme_filter,

                                gtk::Box {
                                    set_orientation: gtk::Orientation::Vertical,
                                    set_hexpand: true,
                                    set_valign: gtk::Align::Center,

                                    gtk::Label {
                                        set_css_classes: &["label-medium", "settings-row-title"],
                                        set_label: &t!("wallpaper-filter-strength"),
                                        set_halign: gtk::Align::Start,
                                    },
                                    gtk::Label {
                                        set_css_classes: &["label-small", "settings-row-subtitle"],
                                        set_label: &t!("common-filter-strength-description"),
                                        set_halign: gtk::Align::Start,
                                        set_xalign: 0.0,
                                        set_wrap: true,
                                        set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                                    },
                                },

                                gtk::SpinButton {
                                    set_valign: gtk::Align::Center,
                                    set_range: (0.0, 1.0),
                                    set_increments: (0.1, 0.1),
                                    set_digits: 2,
                                    #[watch]
                                    #[block_signal(filter_strength_handler)]
                                    set_value: model.filter_strength,
                                    connect_value_changed[sender] => move |s| {
                                        sender.input(WallpaperSettingsInput::FilterStrengthChanged(s.value()));
                                    } @filter_strength_handler,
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
        let grid = WallpaperGridModel::builder()
            .launch(WallpaperGridInit {
                thumbnail_width: 160,
                thumbnail_height: 90,
                // Three rows and the padding around them.
                min_height: 90 * 3 + 24,
                propagate_natural_height: false,
            })
            .forward(sender.input_sender(), |output| match output {
                WallpaperGridOutput::Clicked(path) => {
                    WallpaperSettingsInput::WallpaperClicked(path)
                }
            });

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let wallpaper_dir = config_manager().config().wallpaper().wallpaper_dir().get();
            sender_clone.input(WallpaperSettingsInput::WallpaperDirectoryEffect(
                wallpaper_dir,
            ));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().content_fit().get();
            sender_clone.input(WallpaperSettingsInput::ContentFitEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .apply_theme_filter()
                .get();
            sender_clone.input(WallpaperSettingsInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .theme_filter_strength()
                .get();
            sender_clone.input(WallpaperSettingsInput::FilterStrengthEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().cycle_enabled().get();
            sender_clone.input(WallpaperSettingsInput::CycleEnabledEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().cycle_interval().get();
            sender_clone.input(WallpaperSettingsInput::CycleIntervalEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .cycle_interval_unit()
                .get();
            sender_clone.input(WallpaperSettingsInput::CycleUnitEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().cycle_order().get();
            sender_clone.input(WallpaperSettingsInput::CycleOrderEffect(value));
        });

        let model = WallpaperSettingsModel {
            grid,
            wallpaper_directory: config_manager()
                .config()
                .wallpaper()
                .wallpaper_dir()
                .get_untracked(),
            content_fit: config_manager()
                .config()
                .wallpaper()
                .content_fit()
                .get_untracked(),
            apply_theme_filter: config_manager()
                .config()
                .wallpaper()
                .apply_theme_filter()
                .get_untracked(),
            filter_strength: config_manager()
                .config()
                .wallpaper()
                .theme_filter_strength()
                .get_untracked()
                .get(),
            cycle_enabled: config_manager()
                .config()
                .wallpaper()
                .cycle_enabled()
                .get_untracked(),
            cycle_interval: config_manager()
                .config()
                .wallpaper()
                .cycle_interval()
                .get_untracked(),
            cycle_unit: config_manager()
                .config()
                .wallpaper()
                .cycle_interval_unit()
                .get_untracked(),
            cycle_order: config_manager()
                .config()
                .wallpaper()
                .cycle_order()
                .get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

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
            WallpaperSettingsInput::WallpaperClicked(path) => {
                set_wallpaper(&path);
            }
            WallpaperSettingsInput::SearchChanged(text) => {
                self.grid.emit(WallpaperGridInput::SetSearch(text));
            }
            WallpaperSettingsInput::ClearSearch => {
                widgets.search_entry.set_text("");
            }
            WallpaperSettingsInput::ChangeWallpaperDirectoryClicked => {
                let dialog = gtk::FileDialog::builder()
                    .title(t!("wallpaper-choose-folder-dialog-title"))
                    .modal(true)
                    .build();

                dialog.select_folder(gtk::Window::NONE, gio::Cancellable::NONE, move |result| {
                    if let Ok(file) = result
                        && let Some(path) = file.path()
                    {
                        config_manager().update_config(|config| {
                            config.wallpaper.wallpaper_dir = path.to_string_lossy().to_string();
                        });
                    }
                });
            }
            WallpaperSettingsInput::ContentFitChanged(content_fit) => {
                config_manager().update_config(|config| {
                    config.wallpaper.content_fit = content_fit;
                });
            }
            WallpaperSettingsInput::ThemeFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.wallpaper.apply_theme_filter = apply;
                })
            }
            WallpaperSettingsInput::FilterStrengthChanged(strength) => config_manager()
                .update_config(|config| {
                    config.wallpaper.theme_filter_strength = ThemeFilterStrength::new(strength)
                }),
            WallpaperSettingsInput::CycleEnabledChanged(value) => {
                config_manager().update_config(|config| {
                    config.wallpaper.cycle_enabled = value;
                });
            }
            WallpaperSettingsInput::CycleIntervalChanged(value) => {
                config_manager().update_config(|config| {
                    config.wallpaper.cycle_interval = value;
                });
            }
            WallpaperSettingsInput::CycleUnitChanged(value) => {
                config_manager().update_config(|config| {
                    config.wallpaper.cycle_interval_unit = value;
                    // The new unit may not allow an interval this short.
                    config.wallpaper.cycle_interval =
                        config.wallpaper.cycle_interval.max(value.min_interval());
                });
            }
            WallpaperSettingsInput::CycleOrderChanged(value) => {
                config_manager().update_config(|config| {
                    config.wallpaper.cycle_order = value;
                });
            }

            WallpaperSettingsInput::WallpaperDirectoryEffect(path) => {
                self.grid
                    .emit(WallpaperGridInput::SetDirectory(path.clone()));
                self.wallpaper_directory = path;
            }
            WallpaperSettingsInput::ContentFitEffect(content_fit) => {
                self.content_fit = content_fit;
            }
            WallpaperSettingsInput::ThemeFilterEffect(filter) => {
                self.apply_theme_filter = filter;
            }
            WallpaperSettingsInput::FilterStrengthEffect(filter) => {
                self.filter_strength = filter;
            }
            WallpaperSettingsInput::CycleEnabledEffect(value) => {
                self.cycle_enabled = value;
            }
            WallpaperSettingsInput::CycleIntervalEffect(value) => {
                self.cycle_interval = value;
            }
            WallpaperSettingsInput::CycleUnitEffect(value) => {
                self.cycle_unit = value;
            }
            WallpaperSettingsInput::CycleOrderEffect(value) => {
                self.cycle_order = value;
            }
        }

        self.update_view(widgets, sender);
    }
}

impl WallpaperSettingsModel {
    fn directory_label(&self) -> String {
        if self.wallpaper_directory.is_empty() {
            t!("common-not-set")
        } else {
            self.wallpaper_directory.clone()
        }
    }
}
