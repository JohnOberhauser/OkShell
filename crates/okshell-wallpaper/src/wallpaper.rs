use crate::video_paintable::VideoPaintable;
use gtk4::prelude::{Cast, IsA};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use okshell_cache::wallpaper::{
    WallpaperStateStoreFields, current_wallpaper_texture, current_wallpaper_video, wallpaper_store,
};
use okshell_common::scoped_effects::EffectScope;
use okshell_config::config_manager::config_manager;
use okshell_config::schema::config::ConfigStoreFields;
use okshell_config::schema::wallpaper::{ContentFit, WallpaperStoreFields};
use reactive_graph::prelude::{Get, GetUntracked};
use relm4::gtk::gdk;
use relm4::gtk::glib;
use relm4::gtk::prelude::{GtkWindowExt, WidgetExt};
use relm4::{Component, ComponentParts, ComponentSender, gtk};

const TRANSITION_DURATION_MS: u32 = 200;

#[derive(Debug, Clone)]
pub struct WallpaperModel {
    content_fit: ContentFit,
    _effects: EffectScope,
}

#[derive(Debug)]
pub enum WallpaperInput {
    WallpaperChanged(u64),
    ContentFitChanged(ContentFit),
}

#[derive(Debug)]
pub enum WallpaperOutput {}

pub struct WallpaperInit {
    pub monitor: gdk::Monitor,
}

#[relm4::component(pub)]
impl Component for WallpaperModel {
    type CommandOutput = ();
    type Input = WallpaperInput;
    type Output = WallpaperOutput;
    type Init = WallpaperInit;

    view! {
        #[root]
        #[name = "root"]
        gtk::Window {
            add_css_class: "wallpaper-window",
            set_decorated: false,
            set_visible: true,

            #[name = "stack"]
            gtk::Stack {
                set_transition_type: gtk::StackTransitionType::Crossfade,
                set_transition_duration: TRANSITION_DURATION_MS,
                set_hexpand: true,
                set_vexpand: true,
            }
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        root.init_layer_shell();
        root.set_monitor(Some(&params.monitor));
        root.set_namespace(Some("okshell-wallpaper"));
        root.set_layer(Layer::Background);
        root.set_exclusive_zone(-1);
        root.set_anchor(Edge::Top, true);
        root.set_anchor(Edge::Bottom, true);
        root.set_anchor(Edge::Left, true);
        root.set_anchor(Edge::Right, true);

        let mut effects = EffectScope::new();

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let revision = wallpaper_store().revision().get();
            sender_clone.input(WallpaperInput::WallpaperChanged(revision));
        });

        let sender_clone = sender.clone();
        effects.push(move |_| {
            let value = config_manager().config().wallpaper().content_fit().get();
            sender_clone.input(WallpaperInput::ContentFitChanged(value));
        });

        let model = WallpaperModel {
            content_fit: config_manager()
                .config()
                .wallpaper()
                .content_fit()
                .get_untracked(),
            _effects: effects,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::Input,
        _sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            WallpaperInput::WallpaperChanged(revision) => {
                let Some(texture) = current_wallpaper_texture() else {
                    while let Some(child) = widgets.stack.first_child() {
                        widgets.stack.remove(&child);
                    }
                    return;
                };

                let name = format!("wallpaper-{revision}");
                let stack = &widgets.stack;

                let fit = gtk_content_fit(&self.content_fit);
                let widget = match current_wallpaper_video() {
                    Some(video) => {
                        make_wallpaper_widget(&VideoPaintable::shared(&video, &texture), fit)
                    }
                    None => make_wallpaper_widget(&texture, fit),
                };
                remove_hidden_children(stack);
                stack.add_named(&widget, Some(&name));
                transition_stack(stack, widget);
            }
            WallpaperInput::ContentFitChanged(content_fit) => {
                self.content_fit = content_fit;
                let fit = gtk_content_fit(&self.content_fit);
                let mut child = widgets.stack.first_child();
                while let Some(widget) = child {
                    child = widget.next_sibling();
                    if let Some(picture) = widget.downcast_ref::<gtk::Picture>() {
                        picture.set_content_fit(fit);
                    }
                }
            }
        }
    }
}

/// Removes wallpapers that were replaced before they were shown, or that are still
/// fading out. Otherwise, they add up while wallpapers change faster than they fade,
/// and each animated one keeps an `ffmpeg` process running.
fn remove_hidden_children(stack: &gtk::Stack) {
    let visible = stack.visible_child();
    let mut child = stack.first_child();
    while let Some(widget) = child {
        child = widget.next_sibling();
        if Some(&widget) != visible.as_ref() {
            stack.remove(&widget);
        }
    }
}

/// Fades to `new_child`, then removes all the other children.
fn transition_stack(stack: &gtk::Stack, new_child: gtk::Widget) {
    let stack = stack.clone();
    glib::idle_add_local_once(move || {
        // The wallpaper may have been cleared in the meantime.
        if new_child.parent().as_ref() != Some(stack.upcast_ref()) {
            return;
        }
        stack.set_visible_child(&new_child);

        glib::timeout_add_local_once(
            std::time::Duration::from_millis(TRANSITION_DURATION_MS as u64 + 50),
            move || {
                // Only the latest wallpaper cleans up. It removes every other child
                // and not just the one before it, because when wallpapers change
                // quickly, some are replaced before they are ever visible.
                if stack.last_child().as_ref() != Some(&new_child) {
                    return;
                }
                while let Some(old) = new_child.prev_sibling() {
                    stack.remove(&old);
                }
            },
        );
    });
}

fn make_wallpaper_widget(
    paintable: &impl IsA<gdk::Paintable>,
    content_fit: gtk::ContentFit,
) -> gtk::Widget {
    let picture = gtk::Picture::for_paintable(paintable);
    picture.set_hexpand(true);
    picture.set_vexpand(true);
    picture.set_content_fit(content_fit);
    picture.set_can_shrink(true);
    picture.upcast()
}

fn gtk_content_fit(content_fit: &ContentFit) -> gtk::ContentFit {
    match content_fit {
        ContentFit::Contain => gtk::ContentFit::Contain,
        ContentFit::Cover => gtk::ContentFit::Cover,
        ContentFit::Fill => gtk::ContentFit::Fill,
        ContentFit::ScaleDown => gtk::ContentFit::ScaleDown,
    }
}
