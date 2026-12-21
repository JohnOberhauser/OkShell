use okshell_common::rotated_bin::{RotatedBin, Rotation};
use okshell_config::schema::bars::{MediaInfoConfig, VerticalTextDirection};
use okshell_utils::marquee::start_marquee;
use okshell_utils::media::{
    ActivePlayerEvent, PlayerEvent, select_adjacent_player, spawn_active_player_watcher,
};
use relm4::gtk::glib;
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_media::core::player::Player;

/// The active player's title and artist. Clicking opens the media menu,
/// scrolling switches between players. Hidden when there is no player.
pub(crate) struct MediaInfoModel {
    player: Option<Arc<Player>>,
    show_artist: bool,
    title: String,
    artist: String,
    title_label: gtk::Label,
    artist_label: gtk::Label,
    title_scroller: gtk::ScrolledWindow,
    artist_scroller: gtk::ScrolledWindow,
    marquees: Vec<glib::SourceId>,
}

#[derive(Debug)]
pub(crate) enum MediaInfoInput {}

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
        gtk::Box {
            add_css_class: "media-info-bar-widget",
            set_hexpand: orientation == gtk::Orientation::Vertical,
            set_vexpand: orientation == gtk::Orientation::Horizontal,
            set_halign: gtk::Align::Center,
            set_valign: gtk::Align::Center,
            #[watch]
            set_visible: model.player.is_some(),

            gtk::Button {
                set_css_classes: &["ok-button-surface", "ok-bar-widget"],
                connect_clicked[sender] => move |_| {
                    sender.output(MediaInfoOutput::Clicked).unwrap_or_default();
                },

                #[local_ref]
                bin -> RotatedBin {},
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
        let (title_label, title_scroller) = scrolling_label("label-small-bold-variant", max_length);
        let (artist_label, artist_scroller) = scrolling_label("label-small-bold", max_length);
        artist_scroller.set_visible(false);

        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .width_request(min_length)
            .build();
        content.append(&title_scroller);
        content.append(&artist_scroller);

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

        let marquees = vec![
            start_marquee(&title_scroller),
            start_marquee(&artist_scroller),
        ];

        let model = MediaInfoModel {
            player: None,
            show_artist: config.show_artist,
            title: String::new(),
            artist: String::new(),
            title_label,
            artist_label,
            title_scroller,
            artist_scroller,
            marquees,
        };

        let widgets = view_output!();

        ComponentParts { model, widgets }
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
        let (title, artist) = match &self.player {
            Some(player) => {
                let title = player.metadata.title.get();
                // Some players leave the title empty between tracks or for
                // streams; show which player it is rather than nothing.
                let title = if title.trim().is_empty() {
                    player.identity.get()
                } else {
                    title
                };
                (title, player.metadata.artist.get())
            }
            None => (String::new(), String::new()),
        };

        if title == self.title && artist == self.artist {
            return;
        }
        self.title = title;
        self.artist = artist;

        self.title_label.set_label(&self.title);
        self.artist_label.set_label(&self.artist);
        self.artist_scroller
            .set_visible(self.show_artist && !self.artist.trim().is_empty());

        // Start the new text from the beginning.
        self.title_scroller.hadjustment().set_value(0.0);
        self.artist_scroller.hadjustment().set_value(0.0);
    }
}

impl Drop for MediaInfoModel {
    fn drop(&mut self) {
        for id in self.marquees.drain(..) {
            id.remove();
        }
    }
}

/// A centered one-line label in a scrolled window that is as wide as the text,
/// up to `max_width`, and scrolls (with a marquee) past that.
fn scrolling_label(css_class: &str, max_width: i32) -> (gtk::Label, gtk::ScrolledWindow) {
    let label = gtk::Label::builder()
        .css_classes([css_class])
        .single_line_mode(true)
        .halign(gtk::Align::Center)
        .xalign(0.5)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_width(true)
        .propagate_natural_height(true)
        .max_content_width(max_width)
        .overflow(gtk::Overflow::Hidden)
        .child(&label)
        .build();
    (label, scroller)
}
