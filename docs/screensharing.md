# Screen sharing

When an app asks to share the screen, OkShell can show the options in its own menu.
To use it, tell your compositor's desktop portal to run `okshellshare`, which is installed along with OkShell.
It detects which portal started it, so the command is the same everywhere.

| Can share   | Hyprland | niri | Sway | Umbriel |
| ----------- | -------- | ---- | ---- | ------- |
| A monitor   | Yes      | Yes  | Yes  | Yes     |
| A window    | Yes      | No   | Yes  | Yes     |
| An area     | Yes      | No   | No   | Yes     |
| A workspace | Yes      | No   | No   | No      |

Apps can also limit what can be shared. Options that aren't available are hidden.

If the picker doesn't show, see [Troubleshooting](#troubleshooting).

## Hyprland

Install [`xdg-desktop-portal-hyprland`](https://github.com/hyprwm/xdg-desktop-portal-hyprland), and set the custom picker binary in `~/.config/hypr/xdph.conf`:

```
screencopy {
    custom_picker_binary = okshellshare
}
```

Then restart the portal:

```sh
systemctl --user restart xdg-desktop-portal-hyprland
```

## Sway

Install [`xdg-desktop-portal-wlr`](https://github.com/emersion/xdg-desktop-portal-wlr), and set the chooser in `~/.config/xdg-desktop-portal-wlr/config`:

```ini
[screencast]
chooser_type=dmenu
chooser_cmd=okshellshare
```

Keep `chooser_type=dmenu` as it is. It makes the portal send `okshellshare` the list of monitors and windows to show. You don't need dmenu itself.

Then restart the portal:

```sh
systemctl --user restart xdg-desktop-portal-wlr
```

Sharing a window needs version 0.8.0 or later of the portal.

## niri

niri normally shares the screen through `xdg-desktop-portal-gnome`, which only has its own picker.
To use OkShell's, switch to [`xdg-desktop-portal-wlr`](https://github.com/emersion/xdg-desktop-portal-wlr).

::: warning
This changes how screen sharing works on niri:

- Only monitors can be shared on niri 26.04. Sharing windows needs a protocol that later versions of niri add.
- Rules with `block-out-from "screencast"` don't hide windows from this portal. Use `block-out-from "screen-capture"` for anything that has to stay private.
- niri's dynamic cast target isn't available.

If you need these, keep using `xdg-desktop-portal-gnome`. See [niri's screencasting docs](https://niri-wm.github.io/niri/Screencasting.html).
:::

Install version 0.9.0 or later of the portal. With 0.8.4, what is shared freezes after the first frame on niri 26.04, because of [a bug in the portal](https://github.com/emersion/xdg-desktop-portal-wlr/commit/c0255d7). Some distributions, such as Arch Linux, may still have the older version.

Set the chooser in `~/.config/xdg-desktop-portal-wlr/config` the same way as [for Sway](#sway).

Then make niri use it for screen sharing. Create `~/.config/xdg-desktop-portal/niri-portals.conf`:

```ini
[preferred]
default=gnome;gtk;
org.freedesktop.impl.portal.Access=gtk;
org.freedesktop.impl.portal.Notification=gtk;
org.freedesktop.impl.portal.Secret=gnome-keyring;
org.freedesktop.impl.portal.ScreenCast=wlr;
```

This file replaces the one that comes with niri, so it repeats what is in there. Only the last line is new.

Then restart the portals:

```sh
systemctl --user restart xdg-desktop-portal-wlr xdg-desktop-portal
```

## Umbriel

Install [`xdg-desktop-portal-umbriel`](https://github.com/noctalia-dev/xdg-desktop-portal-umbriel), and set the chooser in `~/.config/xdg-desktop-portal-umbriel/config.toml`:

```toml
[screencast]
chooser_cmd = "okshellshare"
```

This is the portal's own config file, not Umbriel's.

Then restart the portals:

```sh
systemctl --user restart xdg-desktop-portal-umbriel xdg-desktop-portal
```

OkShell's picker shares one thing at a time, and what is shared can't be changed later with Umbriel's `screencast-*` actions. Umbriel's own picker can do both.

Umbriel's portal also shows the picker when an app asks to take a screenshot. Choose a monitor there, because the portal doesn't accept an area for screenshots.

## Troubleshooting

OkShell has to be running for the picker to show.

### The portal can't find okshellshare

This only applies if you installed OkShell from source with `install.sh`, which puts `okshellshare` in `~/.cargo/bin`. The AUR and Nix packages don't install anything there.

The portal may not look in `~/.cargo/bin`. Its log then says `okshellshare: command not found`. Use the full path in the portal's config instead, such as `/home/you/.cargo/bin/okshellshare`.

### Another portal is used

Compositors come with a file that selects their portal, but your own `~/.config/xdg-desktop-portal/portals.conf` is used instead if you have one. In that case, copy it to a file for your compositor in the same folder, such as `sway-portals.conf` or `umbriel-portals.conf`, and set the portal under `[preferred]` in the copy:

```ini
org.freedesktop.impl.portal.ScreenCast=wlr
```

Use `wlr` for Sway and niri, `umbriel` for Umbriel, and `hyprland` for Hyprland.

### It stopped working after switching compositors

The portal service can keep running after you log out, with the settings of the previous compositor. Restart it:

```sh
systemctl --user restart xdg-desktop-portal
```
