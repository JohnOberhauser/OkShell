//! The formats portals use to say what can be shared, and to be told what was
//! chosen.

use anyhow::{Context, bail};
use okshell_screenshare::{ShareRequest, ShareSelection, ShareWindow};
use serde::Deserialize;
use serde_json::json;

/// The portal that started `okshellshare`. Each compositor has its own, except
/// that Sway and niri both use the wlr one.
///
/// It's recognized by what it sends, because the variables of a compositor can
/// be missing from the portal's environment, or left over from another session.
#[derive(Debug, PartialEq)]
pub enum Portal {
    Hyprland,
    Umbriel,
    /// With the lines it sent. It expects one of them back.
    Wlr(Vec<String>),
}

#[derive(Deserialize)]
struct UmbrielRequest {
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    region: bool,
    #[serde(default)]
    windows: Vec<UmbrielWindow>,
}

#[derive(Deserialize)]
struct UmbrielWindow {
    identifier: String,
    #[serde(default)]
    app_id: String,
    #[serde(default)]
    title: String,
}

impl Portal {
    /// Takes the contents of `XDPH_WINDOW_SHARING_LIST`, which only Hyprland's
    /// portal sets.
    pub fn from_hyprland(windows: &str) -> (Self, ShareRequest) {
        let request = ShareRequest {
            monitors: true,
            regions: true,
            workspaces: true,
            windows: parse_hyprland_windows(windows),
        };
        (Self::Hyprland, request)
    }

    /// Takes what the other portals write to stdin.
    pub fn from_stdin(input: &str) -> anyhow::Result<(Self, ShareRequest)> {
        if input.trim_start().starts_with('{') {
            let request: UmbrielRequest =
                serde_json::from_str(input).context("Umbriel's portal sent an invalid request")?;
            return Ok((Self::Umbriel, request.into()));
        }

        let lines: Vec<_> = input.lines().map(str::to_owned).collect();
        let request = ShareRequest {
            monitors: lines.iter().any(|line| wlr_monitor(line).is_some()),
            windows: lines.iter().filter_map(|line| wlr_window(line)).collect(),
            ..Default::default()
        };
        if !request.monitors && request.windows.is_empty() {
            bail!(
                "No portal said what can be shared. If this was started by \
                 xdg-desktop-portal-wlr, set `chooser_type=dmenu` in its config"
            );
        }
        Ok((Self::Wlr(lines), request))
    }

    /// What to print for the portal. `None` if there is nothing to print.
    pub fn reply(&self, selection: Option<&ShareSelection>) -> Option<String> {
        match self {
            Self::Hyprland => selection.map(hyprland_reply),
            Self::Umbriel => {
                let selections: Vec<_> =
                    selection.and_then(umbriel_selection).into_iter().collect();
                Some(json!({ "selections": selections }).to_string())
            }
            Self::Wlr(lines) => {
                let selection = selection?;
                let line = lines.iter().find(|line| match selection {
                    ShareSelection::Monitor { output } => {
                        wlr_monitor(line) == Some(output.as_str())
                    }
                    ShareSelection::Window { id } => {
                        wlr_window(line).is_some_and(|window| window.id == *id)
                    }
                    _ => false,
                });
                line.cloned()
            }
        }
    }
}

impl From<UmbrielRequest> for ShareRequest {
    fn from(request: UmbrielRequest) -> Self {
        Self {
            monitors: request.types.iter().any(|kind| kind == "monitor"),
            regions: request.region,
            workspaces: false,
            windows: request
                .windows
                .into_iter()
                .map(|window| ShareWindow {
                    id: window.identifier,
                    app_id: window.app_id,
                    title: window.title,
                })
                .collect(),
        }
    }
}

/// Parses `<id>[HC>]<class>[HT>]<title>[HE>]<mapped id>[HA>]`, repeated.
fn parse_hyprland_windows(input: &str) -> Vec<ShareWindow> {
    input
        .split("[HA>]")
        .filter_map(|part| {
            let (id, rest) = part.split_once("[HC>]")?;
            let (class, title) = rest.split_once("[HT>]")?;
            let title = title.split("[HE>]").next().unwrap_or(title);
            Some(ShareWindow {
                id: id.trim().to_owned(),
                app_id: class.trim().to_owned(),
                title: title.trim().to_owned(),
            })
        })
        .collect()
}

fn hyprland_reply(selection: &ShareSelection) -> String {
    let selection = match selection {
        ShareSelection::Monitor { output } => format!("screen:{output}"),
        ShareSelection::Region {
            output,
            x,
            y,
            width,
            height,
        } => format!("region:{output}@{x},{y},{width},{height}"),
        ShareSelection::Workspace { name } => format!("workspace:{name}"),
        ShareSelection::Window { id } => format!("window:{id}"),
    };
    format!("[SELECTION]/{selection}")
}

fn umbriel_selection(selection: &ShareSelection) -> Option<serde_json::Value> {
    match selection {
        ShareSelection::Monitor { output } => Some(json!({ "kind": "monitor", "output": output })),
        ShareSelection::Region {
            output,
            x,
            y,
            width,
            height,
        } => Some(json!({
            "kind": "region", "output": output,
            "x": x, "y": y, "width": width, "height": height,
        })),
        ShareSelection::Window { id } => Some(json!({ "kind": "window", "identifier": id })),
        ShareSelection::Workspace { .. } => None,
    }
}

/// The name in `Monitor: <name> <description>`.
fn wlr_monitor(line: &str) -> Option<&str> {
    line.strip_prefix("Monitor: ")?.split_whitespace().next()
}

/// Parses `Window: <title> (<id>)`.
fn wlr_window(line: &str) -> Option<ShareWindow> {
    let (title, id) = line
        .strip_prefix("Window: ")?
        .strip_suffix(')')?
        .rsplit_once(" (")?;
    Some(ShareWindow {
        id: id.to_owned(),
        app_id: String::new(),
        title: title.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(output: &str) -> ShareSelection {
        ShareSelection::Monitor {
            output: output.into(),
        }
    }

    fn window(id: &str) -> ShareSelection {
        ShareSelection::Window { id: id.into() }
    }

    fn region() -> ShareSelection {
        ShareSelection::Region {
            output: "DP-1".into(),
            x: 1,
            y: 2,
            width: 30,
            height: 40,
        }
    }

    fn share_window(id: &str, app_id: &str, title: &str) -> ShareWindow {
        ShareWindow {
            id: id.into(),
            app_id: app_id.into(),
            title: title.into(),
        }
    }

    #[test]
    fn hyprland() {
        let list = "12[HC>]kitty[HT>]~ [1][HE>]0[HA>]34[HC>]firefox[HT>]Home[HE>]0[HA>]";
        let (portal, request) = Portal::from_hyprland(list);
        assert!(request.monitors && request.regions && request.workspaces);
        assert_eq!(
            request.windows,
            [
                share_window("12", "kitty", "~ [1]"),
                share_window("34", "firefox", "Home")
            ]
        );

        let workspace = ShareSelection::Workspace { name: "3".into() };
        for (selection, expected) in [
            (monitor("DP-1"), "[SELECTION]/screen:DP-1"),
            (region(), "[SELECTION]/region:DP-1@1,2,30,40"),
            (workspace, "[SELECTION]/workspace:3"),
            (window("12"), "[SELECTION]/window:12"),
        ] {
            assert_eq!(portal.reply(Some(&selection)).unwrap(), expected);
        }
        assert_eq!(portal.reply(None), None);

        // Nothing is open.
        assert!(Portal::from_hyprland("").1.windows.is_empty());
    }

    #[test]
    fn umbriel() {
        let input = json!({
            "multiple": false, "types": ["monitor", "window"], "region": true,
            "outputs": [{"name": "DP-1", "title": "DP-1", "focused": true}],
            "windows": [{"identifier": "abc", "app_id": "kitty", "title": "~"}],
        });
        let (portal, request) = Portal::from_stdin(&format!("{input}\n")).unwrap();
        assert_eq!(portal, Portal::Umbriel);
        assert!(request.monitors && request.regions && !request.workspaces);
        assert_eq!(request.windows, [share_window("abc", "kitty", "~")]);

        let reply = |selection: Option<&ShareSelection>| -> serde_json::Value {
            serde_json::from_str(&portal.reply(selection).unwrap()).unwrap()
        };
        assert_eq!(
            reply(Some(&monitor("DP-1"))),
            json!({"selections": [{"kind": "monitor", "output": "DP-1"}]})
        );
        assert_eq!(
            reply(Some(&window("abc"))),
            json!({"selections": [{"kind": "window", "identifier": "abc"}]})
        );
        assert_eq!(
            reply(Some(&region())),
            json!({"selections": [{
                "kind": "region", "output": "DP-1", "x": 1, "y": 2, "width": 30, "height": 40,
            }]})
        );
        assert_eq!(reply(None), json!({"selections": []}));
    }

    #[test]
    fn wlr() {
        let input = "Monitor: DP-1 Dell Inc. U2720Q (DP-1)\n\
                     Monitor: DP-10 Other\n\
                     Window: notes (draft) (a1b2)\n";
        let (portal, request) = Portal::from_stdin(input).unwrap();
        assert!(request.monitors && !request.regions && !request.workspaces);
        assert_eq!(request.windows, [share_window("a1b2", "", "notes (draft)")]);

        // The portal only accepts its own lines.
        let lines: Vec<_> = input.lines().collect();
        assert_eq!(portal.reply(Some(&monitor("DP-1"))).unwrap(), lines[0]);
        assert_eq!(portal.reply(Some(&monitor("DP-10"))).unwrap(), lines[1]);
        assert_eq!(portal.reply(Some(&window("a1b2"))).unwrap(), lines[2]);
        assert_eq!(portal.reply(Some(&monitor("DP-2"))), None);
        assert_eq!(portal.reply(None), None);
    }

    #[test]
    fn wlr_with_one_kind_of_source() {
        let (_, request) = Portal::from_stdin("Monitor: eDP-1 BOE\n").unwrap();
        assert!(request.monitors && request.windows.is_empty());
        let (_, request) = Portal::from_stdin("Window: a (b)\n").unwrap();
        assert!(!request.monitors && request.windows.len() == 1);
    }

    #[test]
    fn fails_if_no_portal_sent_anything() {
        assert!(Portal::from_stdin("").is_err());
        assert!(Portal::from_stdin("{").is_err());
    }
}
