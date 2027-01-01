/// The running compositor's name. The compositors' own variables come first,
/// since `XDG_CURRENT_DESKTOP` is sometimes overridden, e.g. to pick a portal.
pub fn compositor_name() -> String {
    name_from_env(|key| std::env::var(key).ok())
}

fn name_from_env(env: impl Fn(&str) -> Option<String>) -> String {
    let var = |key| env(key).filter(|value| !value.is_empty());

    for (key, name) in [
        ("HYPRLAND_INSTANCE_SIGNATURE", "Hyprland"),
        ("NIRI_SOCKET", "Niri"),
        ("UMBRIEL_SOCKET", "Umbriel"),
        ("SWAYSOCK", "Sway"),
    ] {
        if var(key).is_some() {
            return name.to_owned();
        }
    }

    // A colon-separated list, most specific first.
    var("XDG_CURRENT_DESKTOP")
        .and_then(|desktops| {
            desktops
                .split(':')
                .find(|d| !d.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "Wayland".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compositor(vars: &[(&str, &str)]) -> String {
        name_from_env(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn compositor_variables_beat_the_desktop_name() {
        let vars = [
            ("XDG_CURRENT_DESKTOP", "GNOME"),
            ("HYPRLAND_INSTANCE_SIGNATURE", "abc"),
        ];
        assert_eq!(compositor(&vars), "Hyprland");
    }

    #[test]
    fn unknown_compositors_use_the_desktop_name() {
        assert_eq!(
            compositor(&[("XDG_CURRENT_DESKTOP", "river:wlroots")]),
            "river"
        );
        assert_eq!(compositor(&[("XDG_CURRENT_DESKTOP", "")]), "Wayland");
        assert_eq!(compositor(&[]), "Wayland");
    }
}
