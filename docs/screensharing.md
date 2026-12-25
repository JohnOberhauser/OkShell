# Screen sharing

## Hyprland

If you use xdph, you can make OkShell show the screen sharing options.
In your `~/.config/hypr/xdph.conf` file set the custom picker binary to `okshellshare`.

```
screencopy {
    custom_picker_binary = okshellshare
}
```

## niri

OkShell's picker doesn't work on niri. Screen sharing there uses `xdg-desktop-portal-gnome`, which shows its own picker.
See [niri's screencasting docs](https://niri-wm.github.io/niri/Screencasting.html) to set it up.

## Sway

OkShell's picker doesn't work on Sway. Screen sharing there uses [`xdg-desktop-portal-wlr`](https://github.com/emersion/xdg-desktop-portal-wlr), which has its own way of choosing what to share.

## Umbriel

OkShell's picker doesn't work on Umbriel. Install [`xdg-desktop-portal-umbriel`](https://github.com/noctalia-dev/xdg-desktop-portal-umbriel), which shows its own picker.
