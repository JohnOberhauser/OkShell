use crate::common_widgets::slide_toggle::SlideToggle;
use okshell_config::schema::bars::{MediaControlButton, MediaControlsConfig};
use okshell_utils::media::{
    ActivePlayerEvent, PlayerEvent, loop_icon, next_loop_mode, next_playback_state,
    next_shuffle_mode, play_pause_icon, shuffle_icon, spawn_active_player_watcher,
};
use relm4::gtk::prelude::*;
use relm4::{Component, ComponentParts, ComponentSender, gtk};
use std::sync::Arc;
use wayle_media::core::player::Player;
use wayle_media::types::{LoopMode, PlaybackState, ShuffleMode};

/// Buttons for the active media player. Hidden when there is no player.
pub(crate) struct MediaControlsModel {
    player: Option<Arc<Player>>,
    buttons: Vec<ControlButton>,
    playback_state: PlaybackState,
    shuffle_mode: ShuffleMode,
    loop_mode: LoopMode,
    toggle: SlideToggle,
}

struct ControlButton {
    kind: MediaControlButton,
    button: gtk::Button,
    image: gtk::Image,
}

#[derive(Debug)]
pub(crate) enum MediaControlsInput {
    Clicked(MediaControlButton),
}

#[derive(Debug)]
pub(crate) enum MediaControlsOutput {}

pub(crate) struct MediaControlsInit {
    pub(crate) orientation: gtk::Orientation,
    pub(crate) config: MediaControlsConfig,
}

#[derive(Debug)]
pub(crate) enum MediaControlsCommandOutput {
    Player(ActivePlayerEvent),
}

#[relm4::component(pub)]
impl Component for MediaControlsModel {
    type CommandOutput = MediaControlsCommandOutput;
    type Input = MediaControlsInput;
    type Output = MediaControlsOutput;
    type Init = MediaControlsInit;

    view! {
        #[root]
        gtk::Revealer {
            #[name = "button_box"]
            gtk::Box {
                add_css_class: "media-controls-bar-widget",
                set_orientation: orientation,
                set_hexpand: orientation == gtk::Orientation::Vertical,
                set_vexpand: orientation == gtk::Orientation::Horizontal,
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,
            },
        }
    }

    fn init(
        params: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let orientation = params.orientation;

        // The config can list a button more than once by hand; show it once.
        let mut kinds: Vec<MediaControlButton> = Vec::new();
        for kind in params.config.buttons {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }

        let buttons = kinds
            .into_iter()
            .map(|kind| {
                let image = gtk::Image::builder()
                    .hexpand(true)
                    .vexpand(true)
                    .halign(gtk::Align::Center)
                    .valign(gtk::Align::Center)
                    .build();
                let button = gtk::Button::builder()
                    .css_classes(["ok-button-surface", "ok-bar-widget"])
                    .child(&image)
                    .build();
                let input = sender.input_sender().clone();
                button.connect_clicked(move |_| input.emit(MediaControlsInput::Clicked(kind)));
                ControlButton {
                    kind,
                    button,
                    image,
                }
            })
            .collect();

        spawn_active_player_watcher(&sender, false, MediaControlsCommandOutput::Player);

        let model = MediaControlsModel {
            player: None,
            buttons,
            playback_state: PlaybackState::Stopped,
            shuffle_mode: ShuffleMode::Unsupported,
            loop_mode: LoopMode::Unsupported,
            toggle: SlideToggle::new(&root, orientation),
        };
        model.refresh_buttons();

        let widgets = view_output!();

        for control in &model.buttons {
            widgets.button_box.append(&control.button);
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
            MediaControlsInput::Clicked(kind) => self.activate(kind),
        }
        self.refresh_buttons();
        self.update_view(widgets, sender);
    }

    fn update_cmd_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        message: Self::CommandOutput,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match message {
            MediaControlsCommandOutput::Player(ActivePlayerEvent::ActivePlayerChanged(player)) => {
                self.player = player;
                self.read_state();
                self.toggle.set_shown(self.player.is_some());
            }
            MediaControlsCommandOutput::Player(ActivePlayerEvent::Player(event)) => match event {
                // Not watched, but nothing to do if it ever arrives.
                PlayerEvent::PositionChanged(_) | PlayerEvent::MetadataChanged => return,
                PlayerEvent::PlaybackStateChanged
                | PlayerEvent::LoopModeChanged
                | PlayerEvent::ShuffleModeChanged
                | PlayerEvent::CapabilitiesChanged => self.read_state(),
            },
        }
        // Without a player the buttons keep their look while the widget slides shut.
        if self.player.is_some() {
            self.refresh_buttons();
        }
        self.update_view(widgets, sender);
    }
}

impl MediaControlsModel {
    fn read_state(&mut self) {
        let Some(player) = &self.player else {
            return;
        };
        self.playback_state = player.playback_state.get();
        self.shuffle_mode = player.shuffle_mode.get();
        self.loop_mode = player.loop_mode.get();
    }

    /// Sends the button's command to the player. Modes are updated right away
    /// so the icon doesn't lag behind the click; the player's own update
    /// follows and corrects it if the command didn't take.
    fn activate(&mut self, kind: MediaControlButton) {
        let Some(player) = self.player.clone() else {
            return;
        };
        match kind {
            MediaControlButton::Shuffle => {
                let mode = next_shuffle_mode(player.shuffle_mode.get());
                self.shuffle_mode = mode;
                tokio::spawn(async move {
                    let _ = player.set_shuffle_mode(mode).await;
                });
            }
            MediaControlButton::Previous => {
                tokio::spawn(async move {
                    let _ = player.previous().await;
                });
            }
            MediaControlButton::PlayPause => {
                self.playback_state = next_playback_state(player.playback_state.get());
                tokio::spawn(async move {
                    let _ = player.play_pause().await;
                });
            }
            MediaControlButton::Next => {
                tokio::spawn(async move {
                    let _ = player.next().await;
                });
            }
            MediaControlButton::Repeat => {
                let mode = next_loop_mode(player.loop_mode.get());
                self.loop_mode = mode;
                tokio::spawn(async move {
                    let _ = player.set_loop_mode(mode).await;
                });
            }
        }
    }

    fn refresh_buttons(&self) {
        for control in &self.buttons {
            let (icon, sensitive) = match control.kind {
                MediaControlButton::Shuffle => (
                    shuffle_icon(self.shuffle_mode),
                    self.capable(|p| p.can_shuffle.get()),
                ),
                MediaControlButton::Previous => (
                    "media-skip-previous-symbolic",
                    self.capable(|p| p.can_go_previous.get()),
                ),
                MediaControlButton::PlayPause => (
                    play_pause_icon(self.playback_state),
                    self.capable(|p| p.can_play.get()),
                ),
                MediaControlButton::Next => (
                    "media-skip-next-symbolic",
                    self.capable(|p| p.can_go_next.get()),
                ),
                MediaControlButton::Repeat => (
                    loop_icon(self.loop_mode),
                    self.capable(|p| p.can_loop.get()),
                ),
            };
            control.image.set_icon_name(Some(icon));
            control.button.set_sensitive(sensitive);
        }
    }

    fn capable(&self, check: impl Fn(&Player) -> bool) -> bool {
        self.player.as_deref().is_some_and(check)
    }
}
