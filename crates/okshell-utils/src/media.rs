use futures::StreamExt;
use futures::stream::{self, BoxStream};
use okshell_common::watch;
use okshell_services::media_service;
use relm4::{Component, ComponentSender};
use std::sync::Arc;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use tracing::warn;
use wayle_media::core::player::Player;
use wayle_media::types::{LoopMode, PlaybackState, ShuffleMode};

/// Something about a player changed. Only the position carries its value;
/// for everything else, read the current value off the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerEvent {
    PlaybackStateChanged,
    MetadataChanged,
    LoopModeChanged,
    ShuffleModeChanged,
    CapabilitiesChanged,
    PositionChanged(Duration),
}

/// What [`spawn_active_player_watcher`] reports.
#[derive(Debug, Clone)]
pub enum ActivePlayerEvent {
    /// A different player became active, or the last one went away. Sent once
    /// on start with the current active player. Events from the previous
    /// player stop before this is sent.
    ActivePlayerChanged(Option<Arc<Player>>),
    /// Something changed on the active player.
    Player(PlayerEvent),
}

pub fn spawn_media_players_watcher<C>(
    sender: &ComponentSender<C>,
    players_changed: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
    active_player_changed: impl Fn() -> C::CommandOutput + Send + Sync + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let service = media_service();

    let players = service.player_list.clone();
    watch!(sender, [players.watch()], |out| {
        let _ = out.send(players_changed());
    });

    let active_player = service.active_player.clone();
    watch!(sender, [active_player.watch()], |out| {
        let _ = out.send(active_player_changed());
    });
}

/// Watches one player until `cancellation_token` is cancelled or the
/// component shuts down. Every event fires once on start with the current
/// state.
pub fn spawn_media_player_watcher<C>(
    player: &Player,
    sender: &ComponentSender<C>,
    cancellation_token: CancellationToken,
    map: impl Fn(PlayerEvent) -> C::CommandOutput + Send + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let mut events = player_events(player, true);
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);
        loop {
            tokio::select! {
                () = &mut shutdown_fut => break,
                () = cancellation_token.cancelled() => break,
                event = events.next() => match event {
                    Some(event) => {
                        if out.send(map(event)).is_err() {
                            break;
                        }
                    }
                    None => break,
                },
            }
        }
    });
}

/// Follows whichever player is active, switching over when the active player
/// changes. For widgets that always control "the" player rather than a
/// specific one.
///
/// Players only poll their position while something watches it, so pass
/// `track_position: false` unless the widget shows it.
pub fn spawn_active_player_watcher<C>(
    sender: &ComponentSender<C>,
    track_position: bool,
    map: impl Fn(ActivePlayerEvent) -> C::CommandOutput + Send + 'static,
) where
    C: Component,
    C::CommandOutput: Send + 'static,
{
    let mut active_players = media_service().active_player.watch().boxed();
    sender.command(move |out, shutdown| async move {
        let shutdown_fut = shutdown.wait();
        tokio::pin!(shutdown_fut);

        // The first value from `active_players` always counts as a change.
        let mut current: Option<Option<Arc<Player>>> = None;
        let mut events: BoxStream<'static, PlayerEvent> = stream::pending().boxed();

        loop {
            let message = tokio::select! {
                () = &mut shutdown_fut => break,
                active = active_players.next() => {
                    let Some(active) = active else { break };
                    // Compare by pointer, not id: a player that restarts keeps
                    // its id but is a new object, and the old one stops updating.
                    let unchanged = current
                        .as_ref()
                        .is_some_and(|current| same_player(current, &active));
                    if unchanged {
                        continue;
                    }
                    // Replacing the stream drops the old player's watchers right
                    // here, so none of its events can arrive after this message.
                    events = match &active {
                        Some(player) => player_events(player, track_position),
                        None => stream::pending().boxed(),
                    };
                    current = Some(active.clone());
                    ActivePlayerEvent::ActivePlayerChanged(active)
                }
                Some(event) = events.next() => ActivePlayerEvent::Player(event),
            };
            if out.send(map(message)).is_err() {
                break;
            }
        }
    });
}

fn same_player(a: &Option<Arc<Player>>, b: &Option<Arc<Player>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// All of a player's events as one stream. Each property yields its current
/// value first, so every event fires once right away.
fn player_events(player: &Player, track_position: bool) -> BoxStream<'static, PlayerEvent> {
    use PlayerEvent::*;

    fn on<T>(
        stream: impl futures::Stream<Item = T> + Send + 'static,
        event: PlayerEvent,
    ) -> BoxStream<'static, PlayerEvent> {
        stream.map(move |_| event).boxed()
    }

    let mut streams = vec![
        on(player.playback_state.watch(), PlaybackStateChanged),
        on(player.metadata.watch(), MetadataChanged),
        on(player.loop_mode.watch(), LoopModeChanged),
        on(player.shuffle_mode.watch(), ShuffleModeChanged),
        on(player.can_shuffle.watch(), CapabilitiesChanged),
        on(player.can_loop.watch(), CapabilitiesChanged),
        on(player.can_go_next.watch(), CapabilitiesChanged),
        on(player.can_go_previous.watch(), CapabilitiesChanged),
        on(player.can_play.watch(), CapabilitiesChanged),
        on(player.can_seek.watch(), CapabilitiesChanged),
    ];
    if track_position {
        streams.push(player.position.watch().map(PositionChanged).boxed());
    }
    stream::select_all(streams).boxed()
}

/// Makes the player `offset` places away from the active one in the player
/// list active, e.g. -1 for the previous player. Does nothing past either end.
pub fn select_adjacent_player(offset: isize) {
    let service = media_service();
    let players = service.player_list.get();
    let Some(active) = service.active_player.get() else {
        return;
    };
    let Some(idx) = players.iter().position(|p| p.id == active.id) else {
        return;
    };
    let Some(target) = idx
        .checked_add_signed(offset)
        .and_then(|target| players.get(target))
    else {
        return;
    };
    let target_id = target.id.clone();
    tokio::spawn(async move {
        let _ = service.set_active_player(Some(target_id)).await;
    });
}

/// Plays or pauses the active player.
pub async fn play_pause() {
    if let Some(player) = media_service().active_player.get()
        && let Err(err) = player.play_pause().await
    {
        warn!(error = %err, "cannot play or pause");
    }
}

/// Goes to the previous track of the active player.
pub async fn previous_track() {
    if let Some(player) = media_service().active_player.get()
        && let Err(err) = player.previous().await
    {
        warn!(error = %err, "cannot go to the previous track");
    }
}

/// Goes to the next track of the active player.
pub async fn next_track() {
    if let Some(player) = media_service().active_player.get()
        && let Err(err) = player.next().await
    {
        warn!(error = %err, "cannot go to the next track");
    }
}

/// The shuffle mode a shuffle button switches to.
pub fn next_shuffle_mode(mode: ShuffleMode) -> ShuffleMode {
    match mode {
        ShuffleMode::On => ShuffleMode::Off,
        ShuffleMode::Off => ShuffleMode::On,
        ShuffleMode::Unsupported => ShuffleMode::Off,
    }
}

/// The loop mode a repeat button switches to: off -> playlist -> track -> off.
pub fn next_loop_mode(mode: LoopMode) -> LoopMode {
    match mode {
        LoopMode::None => LoopMode::Playlist,
        LoopMode::Playlist => LoopMode::Track,
        LoopMode::Track => LoopMode::None,
        LoopMode::Unsupported => LoopMode::None,
    }
}

/// The state a play/pause button is expected to switch to, for showing the
/// right icon before the player confirms.
pub fn next_playback_state(state: PlaybackState) -> PlaybackState {
    match state {
        PlaybackState::Playing => PlaybackState::Paused,
        PlaybackState::Paused | PlaybackState::Stopped => PlaybackState::Playing,
    }
}

pub fn shuffle_icon(mode: ShuffleMode) -> &'static str {
    match mode {
        ShuffleMode::On => "media-shuffle-symbolic",
        ShuffleMode::Off | ShuffleMode::Unsupported => "media-shuffle-off-symbolic",
    }
}

pub fn loop_icon(mode: LoopMode) -> &'static str {
    match mode {
        LoopMode::None | LoopMode::Unsupported => "media-repeat-off-symbolic",
        LoopMode::Track => "media-repeat-once-symbolic",
        LoopMode::Playlist => "media-repeat-symbolic",
    }
}

/// The play/pause button shows what clicking it will do.
pub fn play_pause_icon(state: PlaybackState) -> &'static str {
    match state {
        PlaybackState::Playing => "media-pause-symbolic",
        PlaybackState::Paused | PlaybackState::Stopped => "media-play-symbolic",
    }
}

/// `m:ss`, or `h:mm:ss` from an hour up.
pub fn format_duration(d: Duration) -> String {
    let total_secs = d.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(Duration::from_secs(0)), "0:00");
        assert_eq!(format_duration(Duration::from_secs(65)), "1:05");
        assert_eq!(format_duration(Duration::from_secs(3600)), "1:00:00");
        assert_eq!(format_duration(Duration::from_secs(3725)), "1:02:05");
    }

    #[test]
    fn loop_mode_cycles_off_playlist_track() {
        assert_eq!(next_loop_mode(LoopMode::None), LoopMode::Playlist);
        assert_eq!(next_loop_mode(LoopMode::Playlist), LoopMode::Track);
        assert_eq!(next_loop_mode(LoopMode::Track), LoopMode::None);
        assert_eq!(next_loop_mode(LoopMode::Unsupported), LoopMode::None);
    }

    #[test]
    fn shuffle_mode_toggles() {
        assert_eq!(next_shuffle_mode(ShuffleMode::Off), ShuffleMode::On);
        assert_eq!(next_shuffle_mode(ShuffleMode::On), ShuffleMode::Off);
        assert_eq!(
            next_shuffle_mode(ShuffleMode::Unsupported),
            ShuffleMode::Off
        );
    }
}
