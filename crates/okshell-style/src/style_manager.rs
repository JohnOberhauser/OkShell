use crate::compiled_css;
use crate::style_manager::StyleManagerInput::*;
use crate::style_manager::StyleManagerOutput::QueueFrameRedraw;
use crate::user_css::style::StyleStoreFields;
use crate::user_css::user_style_manager::style_manager;
use okshell_cache::wallpaper::{WallpaperStateStoreFields, source_path, wallpaper_store};
use okshell_config::config_manager::config_manager;
use okshell_config::custom_themes::custom_themes;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::theme::{
    FontStoreFields, Matugen, SizingStoreFields, ThemeAttributes, ThemeAttributesStoreFields,
    ThemeStoreFields, Themes,
};
use okshell_matugen::json_struct::{Font, MatugenTheme, MatugenThemeCustomOnly, OkShell, Sizing};
use okshell_matugen::matugen::{
    apply_matugen_from_image_queued, apply_matugen_from_theme_queued, is_installed,
};
use okshell_matugen::static_theme_mapping::{static_theme, warn_unknown_colors};
use reactive_graph::effect::Effect;
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::{CssProvider, STYLE_PROVIDER_PRIORITY_USER, gdk};
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use tracing::{error, warn};

pub struct StyleManagerModel {
    user_css_provider: CssProvider,
    theme_css_provider: CssProvider,
    attributes_css_provider: CssProvider,
}

#[derive(Debug)]
pub enum StyleManagerInput {
    ReloadUserCss(String),
    ReloadTheme(Themes),
    WallpaperRevisionChanged,
    SetMatugenCssWithWallpaper(Matugen),
    MatugenUpdate(Matugen),
    SetMatugenCssWithStaticTheme(MatugenTheme),
    MatugenComplete(anyhow::Result<String>),
    AttributesUpdate(ThemeAttributes),
}

#[derive(Debug)]
pub enum StyleManagerOutput {
    QueueFrameRedraw,
}

#[relm4::component(pub)]
impl Component for StyleManagerModel {
    type Input = StyleManagerInput;
    type Init = ();
    type Output = StyleManagerOutput;
    type CommandOutput = ();

    view! {
        #[root]
        gtk::Box {}
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let base_css_provider = CssProvider::new();
        let user_css_provider = CssProvider::new();
        let theme_css_provider = CssProvider::new();
        let attributes_css_provider = CssProvider::new();

        let display = gdk::Display::default().expect("No GDK display available");
        gtk::style_context_add_provider_for_display(
            &display,
            &base_css_provider,
            STYLE_PROVIDER_PRIORITY_USER,
        );

        gtk::style_context_add_provider_for_display(
            &display,
            &theme_css_provider,
            STYLE_PROVIDER_PRIORITY_USER + 1,
        );

        gtk::style_context_add_provider_for_display(
            &display,
            &attributes_css_provider,
            STYLE_PROVIDER_PRIORITY_USER + 2,
        );

        gtk::style_context_add_provider_for_display(
            &display,
            &user_css_provider,
            STYLE_PROVIDER_PRIORITY_USER + 3,
        );

        base_css_provider.load_from_string(compiled_css());

        style_manager().watch_style();

        let base_style = style_manager().style();
        let style_sender = sender.clone();
        Effect::new(move || {
            let style = base_style.clone();
            let css = style.css().get();
            style_sender.input(ReloadUserCss(css));
        });

        Effect::new(move || {
            let config = config_manager().config();
            let _ = config.theme().css_file().get();
            style_manager().reload_style();
        });

        let sender_clone = sender.clone();
        Effect::new(move |previous: Option<_>| {
            let config = config_manager().config();
            let theme = config.clone().theme().theme().get();
            let overrides = config.theme().overrides().get().for_theme(&theme).cloned();
            let custom = custom_themes().track(&theme);
            // Applying a theme also updates the user's other programs, so skip it
            // when only themes that aren't in use changed.
            let current = (theme, overrides, custom);
            if previous.as_ref() != Some(&current) {
                sender_clone.input(ReloadTheme(current.0.clone()));
            }
            current
        });

        let sender_clone = sender.clone();
        Effect::new(move || {
            let _revision = wallpaper_store().revision().get();
            sender_clone.input(WallpaperRevisionChanged);
        });

        let sender_clone = sender.clone();
        Effect::new(move || {
            let config = config_manager().config();
            let matugen = config.theme().matugen().get();
            sender_clone.input(MatugenUpdate(matugen));
        });

        let sender_clone = sender.clone();
        Effect::new(move || {
            let config = config_manager().config();
            let attributes = config.theme().attributes().get();
            sender_clone.input(AttributesUpdate(attributes));
        });

        let model = StyleManagerModel {
            user_css_provider,
            theme_css_provider,
            attributes_css_provider,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            ReloadUserCss(css) => {
                self.user_css_provider.load_from_string(&css);
                let _ = sender.output(QueueFrameRedraw);
            }
            ReloadTheme(theme) => {
                let overrides = config_manager()
                    .config()
                    .theme()
                    .overrides()
                    .get_untracked();
                warn_unknown_colors(&theme, &overrides);
                if let Some(static_theme) =
                    static_theme(&theme, &overrides, Some(build_okshell_matugen()))
                {
                    sender.input(SetMatugenCssWithStaticTheme(static_theme));
                } else {
                    if theme == Themes::Default {
                        self.theme_css_provider.load_from_string("");
                    } else if theme == Themes::Wallpaper {
                        let source = source_path();
                        if source.exists() {
                            let matugen =
                                config_manager().config().theme().matugen().get_untracked();
                            sender.input(SetMatugenCssWithWallpaper(matugen));
                        } else {
                            self.theme_css_provider.load_from_string("");
                        }
                    } else {
                        warn!("{theme:?} can't be loaded; using the default colors");
                        self.theme_css_provider.load_from_string("");
                    }
                }
                let _ = sender.output(QueueFrameRedraw);
            }
            WallpaperRevisionChanged => {
                if config_manager().config().theme().theme().get_untracked() == Themes::Wallpaper {
                    let source = source_path();
                    if source.exists() {
                        let matugen = config_manager().config().theme().matugen().get_untracked();
                        sender.input(SetMatugenCssWithWallpaper(matugen));
                    }
                }
            }
            MatugenUpdate(matugen) => {
                if config_manager().config().theme().theme().get_untracked() == Themes::Wallpaper {
                    let source = source_path();
                    if source.exists() {
                        sender.input(SetMatugenCssWithWallpaper(matugen));
                    }
                }
            }
            SetMatugenCssWithStaticTheme(theme) => {
                let sender = sender.clone();
                apply_matugen_from_theme_queued(theme, move |result| {
                    sender.input(MatugenComplete(result));
                });
            }
            SetMatugenCssWithWallpaper(matugen) => {
                if !is_installed() {
                    warn!("The wallpaper theme needs matugen; using the default colors");
                    self.theme_css_provider.load_from_string("");
                    let _ = sender.output(QueueFrameRedraw);
                    return;
                }
                let theme_overrides = MatugenThemeCustomOnly {
                    okshell: build_okshell_matugen(),
                };
                let sender = sender.clone();
                apply_matugen_from_image_queued(
                    source_path(),
                    matugen,
                    theme_overrides,
                    move |result| {
                        sender.input(MatugenComplete(result));
                    },
                );
            }
            MatugenComplete(result) => match result {
                Ok(css) => {
                    self.theme_css_provider.load_from_string(&css);

                    let _ = sender.output(QueueFrameRedraw);
                }
                Err(e) => {
                    error!("Error loading matugen theme: {}", e);
                }
            },
            AttributesUpdate(attributes) => {
                self.attributes_css_provider.load_from_string(&format!(
                    r#":root {{
                        --font-family-primary: {};
                        --font-family-secondary: {};
                        --font-family-tertiary: {};
                        --window-opacity: {};
                        --radius-widget: {}px;
                        --radius-window: {}px;
                        --border-width: {}px;
                    }}"#,
                    if attributes.font.primary.is_empty() {
                        "inherit"
                    } else {
                        &attributes.font.primary
                    },
                    if attributes.font.secondary.is_empty() {
                        "inherit"
                    } else {
                        &attributes.font.secondary
                    },
                    if attributes.font.tertiary.is_empty() {
                        "inherit"
                    } else {
                        &attributes.font.tertiary
                    },
                    attributes.window_opacity.get(),
                    attributes.sizing.radius_widget,
                    attributes.sizing.radius_window,
                    attributes.sizing.border_width,
                ));

                sender.input(ReloadTheme(
                    config_manager().config().theme().theme().get_untracked(),
                ));
            }
        }
    }
}

fn build_okshell_matugen() -> OkShell {
    OkShell {
        font: Font {
            primary: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .primary()
                .get_untracked(),
            secondary: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .primary()
                .get_untracked(),
            tertiary: config_manager()
                .config()
                .theme()
                .attributes()
                .font()
                .primary()
                .get_untracked(),
        },
        sizing: Sizing {
            radius_widget: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_widget()
                .get_untracked(),
            radius_window: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .radius_window()
                .get_untracked(),
            border_width: config_manager()
                .config()
                .theme()
                .attributes()
                .sizing()
                .border_width()
                .get_untracked(),
        },
        opacity: config_manager()
            .config()
            .theme()
            .attributes()
            .window_opacity()
            .get_untracked()
            .get(),
    }
}
