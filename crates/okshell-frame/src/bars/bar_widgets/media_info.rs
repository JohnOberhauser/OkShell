use crate::bars::click_actions::connect_click_actions;
use crate::common_widgets::slide_toggle::SlideToggle;
use okshell_common::rotated_bin::{RotatedBin, Rotation};
use okshell_config::schema::bars::{MediaClickAction, MediaInfoConfig, VerticalTextDirection};
use okshell_utils::launch::run_shell_command;
use okshell_utils::marquee::Marquee;
use okshell_utils::media::{
    ActivePlayerEvent, PlayerEvent, next_track, play_pause, previous_track, select_adjacent_player,
    spawn_active_player_watcher,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_media::core::player::Player;

/// The active player's title and artist. Clicks are configurable,
/// scrolling switches between players. Hidden when there is no player.
pub(crate) struct MediaInfoModel {
    player: Option<Arc<Player>>,
    show_artist: bool,
    title: Marquee,
    artist: Marquee,
    toggle: SlideToggle,
}

#[derive(Debug)]
pub(crate) enum MediaInfoInput {
    /// The widget has finished sliding shut.
    Closed,
}

#[derive(Debug)]
pub(crate) enum MediaInfoOutput {
    Clicked,
}

pub(crate) struct MediaInfoInit {
    pub(crate) orientation: gtk::Orientation,
    pub(crate) config: MediaInfoConfig,
}

#[derive(Debug)]
pub(crate) enum MediaInfoCommandOutput {
    Player(ActivePlayerEvent),
}

#[relm4::component(pub)]
impl Component for MediaInfoModel {
    type CommandOutput = MediaInfoCommandOutput;
    type Input = MediaInfoInput;
    type Output = MediaInfoOutput;
    type Init = MediaInfoInit;

    view! {
        #[root]
        gtk::Revealer {
            gtk::Box {
                add_css_class: "media-info-bar-widget",
                set_hexpand: orientation == gtk::Orientation::Vertical,
                set_vexpand: orientation == gtk::Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                #[name="button"]
                gtk::Button {
                    set_css_classes: &["ok-button-surface", "ok-bar-widget"],

                    #[local_ref]
                    bin -> RotatedBin {},
                },
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let orientation = params.orientation;
        let config = params.config;

        // Track on top, artist below, like the media menu. Each row grows
        // with its text up to `max_length`, then scrolls on its own. The rows
        // are laid out horizontally even on vertical bars; the bin turns them.
        let min_length = config.min_length.min(i32::MAX as u32) as i32;
        let max_length = config
            .max_length
            .max(config.min_length)
            .min(i32::MAX as u32) as i32;
        let title = bar_marquee("label-small-bold-variant", max_length);
        let artist = bar_marquee("label-small-bold", max_length);
        artist.widget().set_visible(false);

        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .width_request(min_length)
            .build();
        content.append(title.widget());
        content.append(artist.widget());

        let rotation = match (orientation, config.vertical_text_direction) {
            (gtk::Orientation::Vertical, VerticalTextDirection::TopToBottom) => Rotation::Clockwise,
            (gtk::Orientation::Vertical, VerticalTextDirection::BottomToTop) => {
                Rotation::CounterClockwise
            }
            _ => Rotation::None,
        };
        let bin = RotatedBin::new(rotation);
        bin.set_child(Some(&content));

        // Capture, so the scrolled windows don't take the wheel for themselves.
        let scroll = gtk::EventControllerScroll::new(
            gtk::EventControllerScrollFlags::VERTICAL | gtk::EventControllerScrollFlags::DISCRETE,
        );
        scroll.set_propagation_phase(gtk::PropagationPhase::Capture);
        scroll.connect_scroll(|_, _, dy| {
            if dy > 0.0 {
                select_adjacent_player(1);
            } else if dy < 0.0 {
                select_adjacent_player(-1);
            }
            glib::Propagation::Stop
        });
        root.add_controller(scroll);

        spawn_active_player_watcher(&sender, false, MediaInfoCommandOutput::Player);

        let toggle = SlideToggle::new(&root, orientation);
        let input = sender.input_sender().clone();
        root.connect_visible_notify(move |root| {
            if !root.get_visible() {
                let _ = input.send(MediaInfoInput::Closed);
            }
        });

        let model = MediaInfoModel {
            player: None,
            show_artist: config.show_artist,
            title,
            artist,
            toggle,
        };

        let widgets = view_output!();

        connect_click_actions(&widgets.button, config.clicks, move |click| {
            match click.action {
                MediaClickAction::Nothing => {}
                MediaClickAction::OpenMenu => {
                    sender.output(MediaInfoOutput::Clicked).unwrap_or_default();
                }
                MediaClickAction::PlayPause => {
                    tokio::spawn(play_pause());
                }
                MediaClickAction::Previous => {
                    tokio::spawn(previous_track());
                }
                MediaClickAction::Next => {
                    tokio::spawn(next_track());
                }
                MediaClickAction::RunCommand => run_shell_command(&click.command),
            }
        });

        ComponentParts { model, widgets }
    }

    fn update(&mut self, message: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match message {
            // Long text would keep scrolling while hidden.
            MediaInfoInput::Closed => {
                if self.player.is_none() {
                    self.set_text("", "");
                }
            }
        }
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            MediaInfoCommandOutput::Player(ActivePlayerEvent::ActivePlayerChanged(player)) => {
                self.player = player;
                self.read_metadata();
                self.toggle.set_shown(self.player.is_some());
            }
            MediaInfoCommandOutput::Player(ActivePlayerEvent::Player(event)) => match event {
                PlayerEvent::MetadataChanged => self.read_metadata(),
                PlayerEvent::PlaybackStateChanged
                | PlayerEvent::LoopModeChanged
                | PlayerEvent::ShuffleModeChanged
                | PlayerEvent::CapabilitiesChanged
                | PlayerEvent::PositionChanged(_) => return,
            },
        }
        self.update_view(widgets, sender);
    }
}

impl MediaInfoModel {
    fn read_metadata(&mut self) {
        // Without a player the old text stays, so it's still there while the widget slides shut.
        let Some(player) = &self.player else {
            return;
        };
        let title = player.metadata.title.get();
        // Some players leave the title empty between tracks or for
        // streams; show which player it is rather than nothing.
        let title = if title.trim().is_empty() {
            player.identity.get()
        } else {
            title
        };
        let artist = player.metadata.artist.get();
        self.set_text(&title, &artist);
    }

    fn set_text(&self, title: &str, artist: &str) {
        // Changed text starts over from the beginning; unchanged text keeps going.
        self.title.set_text(title);
        self.artist.set_text(artist);
        self.artist
            .widget()
            .set_visible(self.show_artist && !artist.trim().is_empty());
    }
}

/// A marquee as wide as its text, up to `max_width`, scrolling past that.
fn bar_marquee(css_class: &str, max_width: i32) -> Marquee {
    let marquee = Marquee::new(css_class);
    let scroller = marquee.widget();
    scroller.set_propagate_natural_width(true);
    scroller.set_propagate_natural_height(true);
    scroller.set_max_content_width(max_width);
    marquee
}
