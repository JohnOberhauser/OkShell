use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use relm4::gtk::glib;

static ICON_INDEX: RwLock<Option<(String, Arc<IconIndex>)>> = RwLock::new(None);

pub struct IconIndex {
    icons: HashMap<String, PathBuf>,
}

impl IconIndex {
    pub fn get_or_build(theme_name: &str) -> Arc<IconIndex> {
        {
            let guard = ICON_INDEX.read().unwrap();
            if let Some((cached_theme, index)) = guard.as_ref()
                && cached_theme == theme_name
            {
                return Arc::clone(index);
            }
        }

        let index = Arc::new(Self::build(theme_name));
        {
            let mut guard = ICON_INDEX.write().unwrap();
            *guard = Some((theme_name.to_string(), Arc::clone(&index)));
        }
        index
    }

    fn build(theme_name: &str) -> Self {
        let mut icons = HashMap::new();
        let bases = icon_base_dirs();

        // Search order follows the freedesktop icon theme spec: the theme in every
        // base dir, then each inherited theme the same way, with hicolor last. So a
        // theme installed system-wide still beats an app's own icon in ~/.local's hicolor.
        let mut search_dirs: Vec<PathBuf> = Vec::new();
        for theme in theme_chain(theme_name, &bases) {
            for base in &bases {
                let dir = base.join(&theme);
                if dir.is_dir() {
                    search_dirs.push(dir);
                }
            }
        }

        // pixmaps fallback
        for d in glib::system_data_dirs() {
            let pixmaps = d.join("pixmaps");
            if pixmaps.is_dir() {
                search_dirs.push(pixmaps);
            }
        }

        // Scan in reverse order so higher-priority dirs overwrite lower ones
        for base in search_dirs.iter().rev() {
            Self::scan_dir(base, &mut icons);
        }

        IconIndex { icons }
    }

    fn scan_dir(dir: &PathBuf, icons: &mut HashMap<String, PathBuf>) {
        let entries = match std::fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                Self::scan_dir(&path, icons);
            } else {
                // Only index image files we can actually load
                let dominated_ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

                match dominated_ext {
                    "png" | "svg" | "xpm" | "jpg" | "jpeg" | "webp" => {}
                    _ => continue,
                }

                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    // Higher-priority dirs were scanned last, so they overwrite
                    icons.insert(stem.to_string(), path);
                }
            }
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&PathBuf> {
        self.icons.get(name)
    }

    /// Invalidate the cache (e.g. when icon theme changes)
    pub fn invalidate() {
        let mut guard = ICON_INDEX.write().unwrap();
        *guard = None;
    }
}

/// Directories that hold icon themes, highest priority first, per the spec:
/// `~/.icons`, `$XDG_DATA_HOME/icons`, then each `$XDG_DATA_DIRS/icons`.
fn icon_base_dirs() -> Vec<PathBuf> {
    let mut bases = vec![
        glib::home_dir().join(".icons"),
        glib::user_data_dir().join("icons"),
    ];
    bases.extend(glib::system_data_dirs().iter().map(|d| d.join("icons")));
    bases
}

/// `theme_name`, then the themes it inherits from (depth-first, in `Inherits=`
/// order), each listed once, and always ending with `hicolor`.
fn theme_chain(theme_name: &str, bases: &[PathBuf]) -> Vec<String> {
    fn visit(theme: &str, bases: &[PathBuf], chain: &mut Vec<String>, depth: usize) {
        // The depth limit and the "already listed" check guard against inheritance loops.
        if depth > 16 || theme.is_empty() || chain.iter().any(|t| t == theme) {
            return;
        }
        chain.push(theme.to_string());
        for parent in inherited_themes(theme, bases) {
            visit(&parent, bases, chain, depth + 1);
        }
    }

    let mut chain = Vec::new();
    visit(theme_name, bases, &mut chain, 0);
    chain.retain(|t| t != "hicolor");
    chain.push("hicolor".to_string());
    chain
}

/// The `Inherits=` list from the theme's `index.theme` (the first one found).
fn inherited_themes(theme: &str, bases: &[PathBuf]) -> Vec<String> {
    let Some(contents) = bases
        .iter()
        .find_map(|base| std::fs::read_to_string(base.join(theme).join("index.theme")).ok())
    else {
        return Vec::new();
    };

    let mut in_icon_theme_section = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            in_icon_theme_section = line == "[Icon Theme]";
        } else if in_icon_theme_section
            && let Some(value) = line.strip_prefix("Inherits")
            && let Some(value) = value.trim_start().strip_prefix('=')
        {
            return value
                .split(',')
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_string)
                .collect();
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A throwaway icon base dir with the given `(theme, inherits)` index files.
    fn base_with_themes(name: &str, themes: &[(&str, &str)]) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("okshell-icon-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        for (theme, inherits) in themes {
            let dir = base.join(theme);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("index.theme"),
                format!(
                    "[Icon Theme]\nName={theme}\nInherits={inherits}\n\n[apps]\nInherits=ignored\n"
                ),
            )
            .unwrap();
        }
        base
    }

    #[test]
    fn follows_inherits_depth_first_with_hicolor_last() {
        let base = base_with_themes(
            "chain",
            &[
                ("candy", "breeze-dark,Adwaita,hicolor"),
                ("breeze-dark", "breeze"),
                ("breeze", "hicolor"),
            ],
        );
        assert_eq!(
            theme_chain("candy", std::slice::from_ref(&base)),
            ["candy", "breeze-dark", "breeze", "Adwaita", "hicolor"]
        );
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn survives_inheritance_loops_and_missing_themes() {
        let base = base_with_themes("loop", &[("a", "b"), ("b", "a")]);
        assert_eq!(
            theme_chain("a", std::slice::from_ref(&base)),
            ["a", "b", "hicolor"]
        );
        assert_eq!(
            theme_chain("missing", std::slice::from_ref(&base)),
            ["missing", "hicolor"]
        );
        let _ = std::fs::remove_dir_all(base);
    }
}
