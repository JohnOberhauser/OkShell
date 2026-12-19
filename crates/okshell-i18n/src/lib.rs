//! Localization for OkShell, using [Fluent](https://projectfluent.org).
//!
//! Translations live in `i18n/<language>/okshell.ftl` and are embedded in the
//! binary. English (`en`) is the fallback: every message must exist there, and
//! any message missing from another language falls back to it.
//!
//! The language is picked once, the first time a message is looked up, from
//! the locale environment variables (`LANGUAGE`, `LC_ALL`, `LC_MESSAGES`,
//! `LANG`, in that order). Changing it needs a restart.
//!
//! # Using it from another crate
//!
//! Add `okshell-i18n` as a dependency, and put an `i18n.toml` next to that
//! crate's `Cargo.toml` (copy the one in `crates/okshell-settings`). Then:
//!
//! ```ignore
//! use okshell_i18n::t;
//!
//! let title = t!("night-light-title");
//! let saved = t!("saved-to", path = file_path);
//! ```
//!
//! `t!` fails to compile if the message id doesn't exist in the English file,
//! or if an argument isn't used by the message.

use i18n_embed::fluent::FluentLanguageLoader;
use i18n_embed::unic_langid::LanguageIdentifier;
use i18n_embed::{DesktopLanguageRequester, LanguageLoader};
use rust_embed::RustEmbed;
use std::sync::LazyLock;
use tracing::warn;

#[doc(hidden)]
pub use i18n_embed_fl::fl as __fl;

/// Fluent domain: the file name of each language's `.ftl` file.
const DOMAIN: &str = "okshell";

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

/// The loader `t!` reads from. Prefer `t!`, which checks message ids at
/// compile time.
pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let fallback: LanguageIdentifier = "en".parse().expect("valid language id");
    let loader = FluentLanguageLoader::new(DOMAIN, fallback);

    if let Err(e) = loader.load_fallback_language(&Localizations) {
        warn!("failed to load fallback translations: {e}");
    }

    let requested = DesktopLanguageRequester::requested_languages();
    if let Err(e) = i18n_embed::select(&loader, &Localizations, &requested) {
        warn!("failed to load translations for {requested:?}: {e}");
    }

    // Fluent wraps arguments in Unicode bidi isolation marks by default. GTK
    // handles text direction itself, and the invisible marks would end up in
    // copied text and string comparisons. This only affects bundles that are
    // already loaded, so it has to come last.
    loader.set_use_isolating(false);

    loader
});

/// Looks up a translated message by id, with optional named arguments.
///
/// ```ignore
/// t!("settings-title")
/// t!("profile-rename-prompt", name = name)
/// ```
#[macro_export]
macro_rules! t {
    ($($args:tt)*) => {
        $crate::__fl!($crate::LANGUAGE_LOADER, $($args)*)
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn english_messages_load() {
        assert_eq!(LANGUAGE_LOADER.get("common-cancel"), "Cancel");
        // Leading whitespace survives only as a {" "} placeable.
        assert_eq!(LANGUAGE_LOADER.get("weather-uv-index-suffix"), " UV index");
    }

    #[test]
    fn arguments_have_no_isolation_marks() {
        let args = HashMap::from([("parent", "Top bar".into()), ("child", "Left".into())]);
        assert_eq!(
            LANGUAGE_LOADER.get_args_concrete("common-breadcrumb", args),
            "Top bar · Left"
        );
    }

    #[test]
    fn plurals_follow_the_count() {
        let get = |seconds: u32| {
            let args = HashMap::from([("seconds", seconds.into())]);
            LANGUAGE_LOADER.get_args_concrete("screenshot-menu-delay-option", args)
        };
        assert_eq!(get(0), "0 seconds");
        assert_eq!(get(1), "1 second");
        assert_eq!(get(5), "5 seconds");
    }

    #[test]
    fn english_file_parses_cleanly() {
        let file = Localizations::get("en/okshell.ftl").expect("embedded English file");
        let source = String::from_utf8(file.data.into_owned()).expect("UTF-8");
        let resource = match fluent_syntax::parser::parse(source.as_str()) {
            Ok(resource) => resource,
            Err((_, errors)) => panic!("okshell.ftl has syntax errors: {errors:?}"),
        };

        // A repeated id would silently replace the earlier message.
        let mut seen = std::collections::HashSet::new();
        for entry in resource.body {
            if let fluent_syntax::ast::Entry::Message(message) = entry {
                let id = message.id.name;
                assert!(seen.insert(id), "okshell.ftl defines `{id}` more than once");
            }
        }
    }
}
