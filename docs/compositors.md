# Compositors

OkShell supports [Hyprland](https://hypr.land/), [niri](https://github.com/niri-wm/niri) and [Umbriel](https://docs.noctalia.dev/umbriel/).
It detects which one is running, so there is nothing to set.

## What works where

Most of OkShell works the same on all of them. These are the differences:

| Feature                                           | Hyprland | niri | Umbriel |
| ------------------------------------------------- | -------- | ---- | ------- |
| Dock and workspaces widgets                       | Yes      | Yes  | Yes     |
| Screenshots and recordings of a region or monitor | Yes      | Yes  | Yes     |
| Screenshots and recordings of a window            | Yes      | No   | Yes     |
| Layout switcher widget                            | Yes      | No   | Yes     |
| OkShell's [screen share picker](/screensharing)   | Yes      | No   | No      |
| Screen sharing in the privacy widget              | Yes      | Yes  | No      |

Options that aren't available on your compositor are hidden.

Umbriel doesn't report when the screen is being shared, so the privacy widget can't show it there.
