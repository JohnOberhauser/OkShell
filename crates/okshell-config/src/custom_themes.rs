//! The user's own themes: one YAML file each in `~/.config/okshell/themes/`.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;
use std::time::Duration;

use notify::{Config as NotifyConfig, RecommendedWatcher, RecursiveMode, Watcher};
use reactive_graph::prelude::{Get, GetUntracked, Set};
use reactive_graph::signal::ArcRwSignal;
use tracing::{error, info, warn};

use crate::config_utils::is_relevant_config_event;
use crate::paths::themes_dir;
use crate::schema::theme::{CustomTheme, CustomThemeId, Themes};

/// Wait for a burst of file events (e.g. an editor saving) to end.
const DEBOUNCE: Duration = Duration::from_millis(200);

type ThemeMap = BTreeMap<CustomThemeId, CustomTheme>;

pub struct CustomThemes {
    themes: ArcRwSignal<Arc<ThemeMap>>,
    /// Held while loading, so an older read can't replace a newer one.
    loading: Mutex<()>,
}

static CUSTOM_THEMES: OnceLock<CustomThemes> = OnceLock::new();

pub fn custom_themes() -> &'static CustomThemes {
    CUSTOM_THEMES.get_or_init(|| CustomThemes {
        themes: ArcRwSignal::new(Arc::new(load_themes(&themes_dir(), &ThemeMap::new()))),
        loading: Mutex::new(()),
    })
}

impl CustomThemes {
    /// All loaded themes. Effects calling this rerun when any of them changes.
    pub fn get(&self) -> Arc<ThemeMap> {
        self.themes.get()
    }

    pub fn get_untracked(&self) -> Arc<ThemeMap> {
        self.themes.get_untracked()
    }

    /// The file contents behind `theme`, if it is a custom theme that exists.
    /// Effects calling this rerun when custom themes change, but only while
    /// `theme` is one.
    pub fn track(&self, theme: &Themes) -> Option<CustomTheme> {
        match theme {
            Themes::Custom(id) => self.get().get(id).cloned(),
            _ => None,
        }
    }

    pub fn path(&self, id: &CustomThemeId) -> PathBuf {
        theme_path(&themes_dir(), id)
    }

    /// Saves `theme` as a new file named after it. Adds a number to the name if
    /// it is taken.
    pub fn create(&self, theme: CustomTheme) -> io::Result<CustomThemeId> {
        let id = create_theme(&themes_dir(), theme)?;
        self.reload();
        Ok(id)
    }

    fn reload(&self) {
        let _loading = self.loading.lock().unwrap_or_else(|e| e.into_inner());
        let current = self.get_untracked();
        let themes = load_themes(&themes_dir(), &current);
        if themes != *current {
            self.themes.set(Arc::new(themes));
            info!("Custom themes reloaded");
        }
    }

    /// Reloads the themes whenever a file changes.
    pub fn watch(&'static self) {
        thread::spawn(move || {
            let dir = themes_dir();
            if let Err(e) = fs::create_dir_all(&dir) {
                error!("failed to create {}: {e}", dir.display());
                return;
            }

            let (tx, rx) = mpsc::channel::<notify::Result<notify::Event>>();
            let mut watcher = match RecommendedWatcher::new(tx, NotifyConfig::default()) {
                Ok(watcher) => watcher,
                Err(e) => {
                    error!("failed to watch custom themes: {e}");
                    return;
                }
            };
            if let Err(e) = watcher.watch(&dir, RecursiveMode::NonRecursive) {
                error!("failed to watch {}: {e}", dir.display());
                return;
            }

            while let Ok(event) = rx.recv() {
                let mut relevant = is_relevant(&event);
                while let Ok(event) = rx.recv_timeout(DEBOUNCE) {
                    relevant |= is_relevant(&event);
                }
                if relevant {
                    self.reload();
                }
            }
        });
    }
}

fn is_relevant(event: &notify::Result<notify::Event>) -> bool {
    match event {
        Ok(event) => is_relevant_config_event(event),
        Err(e) => {
            warn!("custom themes watch error: {e}");
            false
        }
    }
}

fn theme_path(dir: &Path, id: &CustomThemeId) -> PathBuf {
    dir.join(format!("{}.yaml", id.as_str()))
}

/// Loads every theme in `dir`. A file that no longer loads keeps its version from
/// `previous`, so a mistake while editing doesn't drop the theme.
fn load_themes(dir: &Path, previous: &ThemeMap) -> ThemeMap {
    let mut themes = ThemeMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return themes;
    };

    for path in entries.flatten().map(|entry| entry.path()) {
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let id = CustomThemeId::new(stem);

        let parsed = fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|yaml| CustomTheme::parse(&yaml));
        match parsed {
            Ok((theme, problems)) => {
                for problem in problems {
                    warn!("{}: {problem}", path.display());
                }
                themes.insert(id, theme);
            }
            Err(e) => {
                error!("{}: {e}", path.display());
                if let Some(theme) = previous.get(&id) {
                    themes.insert(id, theme.clone());
                }
            }
        }
    }
    themes
}

fn create_theme(dir: &Path, mut theme: CustomTheme) -> io::Result<CustomThemeId> {
    fs::create_dir_all(dir)?;
    let name = theme.name.clone().unwrap_or_default();
    let stem = file_stem(&name);

    let mut number = 1;
    loop {
        let id = if number == 1 {
            CustomThemeId::new(stem.clone())
        } else {
            theme.name = Some(format!("{name} {number}"));
            CustomThemeId::new(format!("{stem}-{number}"))
        };

        // `create_new` never overwrites an existing theme.
        match fs::File::create_new(theme_path(dir, &id)) {
            Ok(mut file) => {
                let yaml = serde_yaml::to_string(&theme).map_err(io::Error::other)?;
                file.write_all(yaml.as_bytes())?;
                return Ok(id);
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => number += 1,
            Err(e) => return Err(e),
        }
    }
}

/// "Rosé Pine copy" -> "rosé-pine-copy"
fn file_stem(name: &str) -> String {
    let words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    if words.is_empty() {
        "theme".to_string()
    } else {
        words.join("-")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAML: &str = "name: Mine\npalette: {A: '#000000', B: '#FFFFFF'}\nroles: {surface: A, on_surface: B, primary: B}\n";

    /// An empty directory that is removed again when the test ends.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new(test: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("okshell-{test}-{}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_broken_edit_keeps_the_last_good_version() {
        let dir = TestDir::new("broken-edit");
        let file = dir.0.join("mine.yaml");
        fs::write(&file, YAML).unwrap();
        fs::write(dir.0.join("notes.txt"), "not a theme").unwrap();
        let loaded = load_themes(&dir.0, &ThemeMap::new());
        assert_eq!(loaded.len(), 1);

        fs::write(&file, "palette: [").unwrap();
        assert_eq!(load_themes(&dir.0, &loaded), loaded);
        assert!(load_themes(&dir.0, &ThemeMap::new()).is_empty());

        fs::remove_file(&file).unwrap();
        assert!(load_themes(&dir.0, &loaded).is_empty());
    }

    #[test]
    fn creating_never_overwrites() {
        let dir = TestDir::new("create");
        let (mut theme, _) = CustomTheme::parse(YAML).unwrap();
        theme.name = Some("Rosé: copy!".to_string());

        let first = create_theme(&dir.0, theme.clone()).unwrap();
        let second = create_theme(&dir.0, theme.clone()).unwrap();
        assert_eq!(first.as_str(), "rosé-copy");
        assert_eq!(second.as_str(), "rosé-copy-2");

        let loaded = load_themes(&dir.0, &ThemeMap::new());
        assert_eq!(loaded[&first], theme);
        assert_eq!(loaded[&second].name.as_deref(), Some("Rosé: copy! 2"));
    }
}
