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
