use crate::menus::list_height::{EXPANDED_MIN_HEIGHT, min_list_height};
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use okshell_cache::wallpaper::set_wallpaper;
use okshell_common::scoped_effects::EffectScope;
use okshell_common::wallpaper_grid::{
    WallpaperGridInit, WallpaperGridInput, WallpaperGridModel, WallpaperGridOutput,
};
use okshell_config::config_manager::config_manager;
use okshell_config::schema::common::ThemeFilterStrength;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::menus::ListHeight;
use okshell_config::schema::theme::{ThemeStoreFields, Themes};
use okshell_config::schema::wallpaper::{ContentFit, WallpaperStoreFields};
use okshell_i18n::t;
use okshell_utils::dropdown::close_on_click;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::prelude::*;
use relm4::gtk::{gio, glib};
use relm4::{
    Component, ComponentController, ComponentParts, ComponentSender, Controller, RelmWidgetExt, gtk,
};
use std::path::PathBuf;
use tracing::info;

/// Tinting the wallpaper with theme colors only makes sense for static themes.
fn tint_available_for(theme: Themes) -> bool {
    !matches!(theme, Themes::Wallpaper | Themes::Default)
}

#[derive(Debug)]
pub(crate) struct WallpaperMenuWidgetModel {
    is_revealed: bool,
    grid: Controller<WallpaperGridModel>,

    wallpaper_directory: String,
    content_fit: ContentFit,

    tint_available: bool,
    apply_theme_filter: bool,
    filter_strength: f64,
    cycle_enabled: bool,

    _effects: EffectScope,
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetInput {
    ParentRevealChanged(bool),
    FileClicked(PathBuf),
    SearchFilterChanged(String),
    SearchFilterActivate,
    ClearSearch,

    ChangeWallpaperDirectoryClicked,
    ContentFitChanged(ContentFit),
    ThemeFilterChanged(bool),
    FilterStrengthChanged(f64),
    CycleEnabledChanged(bool),

    DirectoryEffect(String),
    ContentFitEffect(ContentFit),
    ThemeFilterEffect(bool),
    FilterStrengthEffect(f64),
    CycleEnabledEffect(bool),
    ThemeEffect(Themes),
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetOutput {}

pub(crate) struct WallpaperMenuWidgetInit {
    pub thumbnail_width: i32,
    pub thumbnail_height: i32,
    pub height: ListHeight,
}

#[derive(Debug)]
pub(crate) enum WallpaperMenuWidgetCommandOutput {}

#[relm4::component(pub)]
impl Component for WallpaperMenuWidgetModel {
    type CommandOutput = WallpaperMenuWidgetCommandOutput;
    type Input = WallpaperMenuWidgetInput;
    type Output = WallpaperMenuWidgetOutput;
    type Init = WallpaperMenuWidgetInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Box {
            add_css_class: "wallpaper-menu-widget",
            set_orientation: gtk::Orientation::Vertical,
            set_spacing: 20,

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 20,

                // Header: title + directory on the left, folder button on the right
                gtk::Box {
                    set_orientation: gtk::Orientation::Horizontal,
                    set_spacing: 20,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Vertical,
                        set_hexpand: true,
                        set_valign: gtk::Align::Center,

                        gtk::Label {
                            add_css_class: "label-xl-bold",
                            set_label: &t!("wallpaper-menu-title"),
                            set_xalign: 0.0,
                        },

                        gtk::Label {
                            add_css_class: "label-small",
                            #[watch]
                            set_label: model.wallpaper_directory.as_str(),
                            set_xalign: 0.0,
                            set_wrap: true,
                            set_natural_wrap_mode: gtk::NaturalWrapMode::None,
                        },
                    },

                    gtk::Button {
                        set_css_classes: &["ok-button-primary"],
                        set_valign: gtk::Align::Center,
                        set_tooltip_text: Some(&t!("wallpaper-menu-change-wallpaper-directory")),
                        connect_clicked[sender] => move |_| {
                            sender.input(WallpaperMenuWidgetInput::ChangeWallpaperDirectoryClicked);
                        },

                        gtk::Image {
                            set_icon_name: Some("folder-symbolic"),
                        }
                    },
                },

                // Wallpaper display settings.
                // Wraps like a flexbox: 3 across when there's room,
                // then fewer per row, then a single column on narrow menus.
                gtk::FlowBox {
                    add_css_class: "wallpaper-options",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_selection_mode: gtk::SelectionMode::None,
                    set_homogeneous: true,
                    set_min_children_per_line: 1,
                    set_max_children_per_line: 3,
                    set_column_spacing: 20,
                    set_row_spacing: 12,
                    set_activate_on_single_click: false,

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 10,
                        set_halign: gtk::Align::Start,

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("wallpaper-menu-fit"),
                        },

                        #[name = "content_fit_dropdown"]
                        gtk::DropDown {
                            set_width_request: 150,
                            set_valign: gtk::Align::Center,
                            set_model: Some(&ContentFit::display_names().into_iter().collect::<gtk::StringList>()),
                            #[watch]
                            #[block_signal(handler)]
                            set_selected: model.content_fit.to_index(),
                            connect_selected_notify[sender] => move |dd| {
                                sender.input(WallpaperMenuWidgetInput::ContentFitChanged(
                                    ContentFit::from_index(dd.selected())
                                ));
                            } @handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 10,
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_sensitive: model.tint_available,
                        #[watch]
                        set_tooltip_text: (!model.tint_available)
                            .then(|| t!("wallpaper-menu-tint-unavailable"))
                            .as_deref(),

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("wallpaper-menu-tint-wallpaper"),
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(apply_theme_filter_handler)]
                            set_active: model.apply_theme_filter,
                            connect_state_set[sender] => move |_, enabled| {
                                sender.input(WallpaperMenuWidgetInput::ThemeFilterChanged(enabled));
                                glib::Propagation::Proceed
                            } @apply_theme_filter_handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 10,
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_sensitive: model.tint_available && model.apply_theme_filter,

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("wallpaper-menu-strength"),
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
                                sender.input(WallpaperMenuWidgetInput::FilterStrengthChanged(s.value()));
                            } @filter_strength_handler,
                        },
                    },

                    gtk::Box {
                        set_orientation: gtk::Orientation::Horizontal,
                        set_spacing: 10,
                        set_halign: gtk::Align::Start,

                        gtk::Label {
                            add_css_class: "label-medium-bold",
                            set_label: &t!("wallpaper-menu-cycle"),
                        },

                        gtk::Switch {
                            set_valign: gtk::Align::Center,
                            #[watch]
                            #[block_signal(cycle_enabled_handler)]
                            set_active: model.cycle_enabled,
                            connect_state_set[sender] => move |_, enabled| {
                                sender.input(WallpaperMenuWidgetInput::CycleEnabledChanged(enabled));
                                glib::Propagation::Proceed
                            } @cycle_enabled_handler,
                        },
                    },
                },

                // Search
                #[name = "search_entry"]
                gtk::Entry {
                    add_css_class: "ok-entry-with-border",
                    set_placeholder_text: Some(&t!("common-search")),
                    set_hexpand: true,
                    connect_changed[sender] => move |entry| {
                        sender.input(WallpaperMenuWidgetInput::SearchFilterChanged(entry.text().to_string()));
                    },
                    connect_activate[sender] => move |_| {
                        sender.input(WallpaperMenuWidgetInput::SearchFilterActivate);
                    },
                    set_icon_from_icon_name: (
                        gtk::EntryIconPosition::Secondary,
                        Some("close-symbolic")
                    ),
                    set_icon_activatable: (gtk::EntryIconPosition::Secondary, true),
                    connect_icon_press[sender] => move |_, pos| {
                        if pos == gtk::EntryIconPosition::Secondary {
                            sender.input(WallpaperMenuWidgetInput::ClearSearch);
                        }
                    },
                },
            },

            // Thumbnail grid: scrolls vertically
            model.grid.widget().clone() {
                set_vexpand: params.height.expand_vertically,
            },
        }
    }

    fn init(
        params: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let grid = WallpaperGridModel::builder()
            .launch(WallpaperGridInit {
                thumbnail_width: params.thumbnail_width,
                thumbnail_height: params.thumbnail_height,
                min_height: min_list_height(params.height, EXPANDED_MIN_HEIGHT),
                propagate_natural_height: params.height.expand_vertically,
            })
            .forward(sender.input_sender(), |output| match output {
                WallpaperGridOutput::Clicked(path) => WallpaperMenuWidgetInput::FileClicked(path),
            });

        let mut effects = EffectScope::new();
        let sender_clone = sender.clone();
        effects.push(move |_| {
            let config = config_manager().config();
            let wallpaper_dir = config.wallpaper().wallpaper_dir().get();
            sender_clone.input(WallpaperMenuWidgetInput::DirectoryEffect(wallpaper_dir))
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().content_fit().get();
            sender_clone.input(WallpaperMenuWidgetInput::ContentFitEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .apply_theme_filter()
                .get();
            sender_clone.input(WallpaperMenuWidgetInput::ThemeFilterEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager()
                .config()
                .wallpaper()
                .theme_filter_strength()
                .get();
            sender_clone.input(WallpaperMenuWidgetInput::FilterStrengthEffect(value.get()));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().cycle_enabled().get();
            sender_clone.input(WallpaperMenuWidgetInput::CycleEnabledEffect(value));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().theme().theme().get();
            sender_clone.input(WallpaperMenuWidgetInput::ThemeEffect(value));
        });

        // Store field accessors take `self` by value, so start from a fresh
        // handle for each read.
        let wallpaper_config = || config_manager().config().wallpaper();

        let model = WallpaperMenuWidgetModel {
            is_revealed: false,
            grid,

            wallpaper_directory: "".to_string(),
            content_fit: wallpaper_config().content_fit().get_untracked(),

            tint_available: tint_available_for(
                config_manager().config().theme().theme().get_untracked(),
            ),
            apply_theme_filter: wallpaper_config().apply_theme_filter().get_untracked(),
            filter_strength: wallpaper_config()
                .theme_filter_strength()
                .get_untracked()
                .get(),
            cycle_enabled: wallpaper_config().cycle_enabled().get_untracked(),

            _effects: effects,
        };

        let widgets = view_output!();
        close_on_click(&widgets.content_fit_dropdown);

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
            WallpaperMenuWidgetInput::ParentRevealChanged(revealed) => {
                // If state is changing from hidden to revealed
                if revealed && !self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::OnDemand);
                    }
                    widgets.search_entry.grab_focus();
                // if state is change from revealed to hidden
                } else if !revealed && self.is_revealed {
                    if let Some(window) = widgets.root.toplevel_window() {
                        window.set_keyboard_mode(KeyboardMode::None);
                    }
                    let entry_widget = widgets.search_entry.clone();
                    glib::timeout_add_local_once(
                        std::time::Duration::from_millis(200),
                        move || {
                            entry_widget.set_text("");
                        },
                    );
                }
                self.is_revealed = revealed;
            }
            WallpaperMenuWidgetInput::DirectoryEffect(wallpaper_dir) => {
                info!("dir changed: {}", wallpaper_dir);
                self.grid
                    .emit(WallpaperGridInput::SetDirectory(wallpaper_dir.clone()));
                self.wallpaper_directory = wallpaper_dir;
            }
            WallpaperMenuWidgetInput::FileClicked(path) => {
                set_wallpaper(&path);
            }
            WallpaperMenuWidgetInput::ChangeWallpaperDirectoryClicked => {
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
            WallpaperMenuWidgetInput::ClearSearch => {
                widgets.search_entry.set_text("");
            }
            WallpaperMenuWidgetInput::ContentFitChanged(content_fit) => {
                config_manager().update_config(|config| {
                    config.wallpaper.content_fit = content_fit;
                });
            }
            WallpaperMenuWidgetInput::ThemeFilterChanged(apply) => {
                config_manager().update_config(|config| {
                    config.wallpaper.apply_theme_filter = apply;
                })
            }
            WallpaperMenuWidgetInput::FilterStrengthChanged(strength) => config_manager()
                .update_config(|config| {
                    config.wallpaper.theme_filter_strength = ThemeFilterStrength::new(strength)
                }),
            WallpaperMenuWidgetInput::CycleEnabledChanged(enabled) => {
                config_manager().update_config(|config| {
                    config.wallpaper.cycle_enabled = enabled;
                });
            }

            WallpaperMenuWidgetInput::ContentFitEffect(content_fit) => {
                self.content_fit = content_fit;
            }
            WallpaperMenuWidgetInput::ThemeFilterEffect(filter) => {
                self.apply_theme_filter = filter;
            }
            WallpaperMenuWidgetInput::FilterStrengthEffect(filter) => {
                self.filter_strength = filter;
            }
            WallpaperMenuWidgetInput::CycleEnabledEffect(enabled) => {
                self.cycle_enabled = enabled;
            }
            WallpaperMenuWidgetInput::SearchFilterActivate => {}
            WallpaperMenuWidgetInput::SearchFilterChanged(text) => {
                self.grid.emit(WallpaperGridInput::SetSearch(text));
            }
            WallpaperMenuWidgetInput::ThemeEffect(theme) => {
                self.tint_available = tint_available_for(theme);
            }
        }

        self.update_view(widgets, sender);
    }
}
