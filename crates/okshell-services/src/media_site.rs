//! The site that a browser plays media from, e.g. "YouTube Music".
//!
//! Players only report the browser's name. But browsers can name the audio
//! stream after the tab, like "Track | YouTube Music", so what's left without
//! the track is the site.

use crate::{audio_service, media_service};
use futures::stream::{BoxStream, SelectAll, select_all, unfold};
use futures::{Stream, StreamExt};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use wayle_audio::core::stream::AudioStream;
use wayle_media::core::player::Player;

const SEPARATORS: [&str; 6] = [" | ", " - ", " – ", " — ", " · ", " • "];

/// Longer than this is a slogan or part of the title.
const MAX_SITE_LENGTH: usize = 30;

struct Known {
    track: String,
    site: String,
}

/// The last known site of each player, by id. A stream goes away when paused
/// and can be renamed a moment after the track changes.
static KNOWN: LazyLock<Mutex<HashMap<String, Known>>> = LazyLock::new(Mutex::default);

/// The site `player` plays from, if it's a browser and that can be told.
pub fn player_site(player: &Player) -> Option<String> {
    let streams: Vec<String> = audio_service()
        .playback_streams
        .get()
        .iter()
        .filter(|stream| same_app(player, stream))
        .map(|stream| stream.name.get())
        .collect();
    let track = player.metadata.title.get();

    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let id = player.id.to_string();
    if let Some(site) = streams.iter().find_map(|name| find_site(name, player)) {
        let entry = Known {
            track,
            site: site.clone(),
        };
        known.insert(id, entry);
        return Some(site);
    }

    // With several tabs playing, it may have switched to another one.
    let still_valid = known.get(&id).is_some_and(|known| {
        known.track == track
            || matches!(&streams[..], [name] if name.trim_end().ends_with(&known.site))
    });
    if !still_valid {
        known.remove(&id);
    }
    known.get(&id).map(|known| known.site.clone())
}

/// The site and track in the name of `stream`, if it looks like it has both.
///
/// Only looks at the name: a browser with several tabs playing is a single
/// player, which reports the track of just one of them.
pub fn stream_site(stream: &AudioStream) -> Option<(String, String)> {
    let app = stream.application_name.get().unwrap_or_default();
    let name = stream.name.get();
    let (track, site) = split_site(&name, &app)?;
    Some((site.to_string(), track.to_string()))
}

/// Changes to anything `player_site` depends on.
pub fn site_changes() -> BoxStream<'static, ()> {
    let streams = follow(audio_service().playback_streams.watch(), |stream| {
        stream.name.watch().map(|_| ()).boxed()
    });
    let players = follow(media_service().player_list.watch(), |player| {
        player.metadata.watch().map(|_| ()).boxed()
    });
    select_all([streams, players]).boxed()
}

/// Changes to a list and to each item that's currently in it.
fn follow<T: Send + 'static>(
    lists: impl Stream<Item = Vec<T>> + Send + 'static,
    item_changes: fn(&T) -> BoxStream<'static, ()>,
) -> BoxStream<'static, ()> {
    let items: SelectAll<BoxStream<'static, ()>> = SelectAll::new();
    unfold(
        (lists.boxed(), items),
        move |(mut lists, mut items)| async move {
            tokio::select! {
                Some(list) = lists.next() => items = select_all(list.iter().map(item_changes)),
                Some(()) = items.next() => {}
                else => return None,
            }
            Some(((), (lists, items)))
        },
    )
    .boxed()
}

fn same_app(player: &Player, stream: &AudioStream) -> bool {
    let app = stream.application_name.get().unwrap_or_default();
    same_name(&player.identity.get(), &app)
}

/// Also when one is longer, like "Firefox" and "Mozilla Firefox".
fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

fn find_site(stream_name: &str, player: &Player) -> Option<String> {
    let metadata = &player.metadata;
    let not_site = [
        player.identity.get(),
        metadata.artist.get(),
        metadata.album.get(),
    ];
    site_name(stream_name, &metadata.title.get(), &not_site).map(str::to_string)
}

/// The part of `stream_name` after `track` and the last separator.
fn site_name<'a>(stream_name: &'a str, track: &str, not_site: &[String]) -> Option<&'a str> {
    let track = track.trim();
    if track.is_empty() {
        return None;
    }
    let start = stream_name.find(track)?;
    // Sites put things like "(3) " in front, but it shouldn't start mid-word.
    if stream_name[..start].ends_with(char::is_alphanumeric) {
        return None;
    }
    let rest = &stream_name[start + track.len()..];
    if !SEPARATORS.iter().any(|s| rest.starts_with(s)) {
        return None;
    }
    let (_, site) = split_last(rest)?;
    let excluded = not_site
        .iter()
        .any(|n| n.to_lowercase() == site.to_lowercase());
    (!excluded).then_some(site)
}

/// Splits e.g. "Track | Site", unless the last part is just the app.
fn split_site<'a>(stream_name: &'a str, app: &str) -> Option<(&'a str, &'a str)> {
    let (track, site) = split_last(stream_name)?;
    (!track.is_empty() && !same_name(site, app)).then_some((track, site))
}

/// Splits at the last separator, if what follows can be a site's name.
fn split_last(text: &str) -> Option<(&str, &str)> {
    let (at, separator) = SEPARATORS
        .iter()
        .filter_map(|s| text.rfind(s).map(|at| (at, s)))
        .max()?;
    let site = text[at + separator.len()..].trim();
    let usable = !site.is_empty() && site.chars().count() <= MAX_SITE_LENGTH;
    usable.then_some((text[..at].trim(), site))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sites_are_found() {
        for (name, track, expected) in [
            ("Song | YouTube Music", "Song", Some("YouTube Music")),
            ("(3) A - B - YouTube", "A - B", Some("YouTube")),
            ("Song • Artist | Spotify", "Song", Some("Spotify")),
            // The app or artist isn't a site.
            ("Song - Nightly", "Song", None),
            ("Song | Artist", "Song", None),
            // Another tab, or no title.
            ("Other | YouTube Music", "Song", None),
            ("Resong | YouTube Music", "song", None),
            ("Songs | YouTube Music", "Song", None),
            ("Song", "Song", None),
            ("Song | YouTube Music", "", None),
            ("Song | Listen online for free on SoundCloud", "Song", None),
        ] {
            let not_site = ["Nightly".to_string(), "Artist".to_string(), String::new()];
            assert_eq!(site_name(name, track, &not_site), expected, "{name}");
        }
    }

    #[test]
    fn stream_names_are_split() {
        for (name, expected) in [
            ("A - B | YouTube Music", Some(("A - B", "YouTube Music"))),
            ("Video - YouTube", Some(("Video", "YouTube"))),
            ("Video - Nightly", None),
            ("AudioStream", None),
            (" | YouTube", None),
            ("Song | Listen online for free on SoundCloud", None),
        ] {
            assert_eq!(split_site(name, "Nightly"), expected, "{name}");
        }
    }

    #[test]
    fn apps_are_matched() {
        assert!(same_name("Mozilla Firefox", "firefox"));
        assert!(!same_name("Spotify", "Firefox"));
        assert!(!same_name("", "Firefox"));
    }
}
