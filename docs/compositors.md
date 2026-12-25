# Compositors

OkShell supports [Hyprland](https://hypr.land/), [niri](https://github.com/niri-wm/niri), [Sway](https://swaywm.org/) and [Umbriel](https://docs.noctalia.dev/umbriel/).
It detects which one is running, so there is nothing to set.

## What works where

Most of OkShell works the same on all of them. These are the differences:

| Feature                                           | Hyprland | niri | Sway | Umbriel |
| ------------------------------------------------- | -------- | ---- | ---- | ------- |
| Dock and workspaces widgets                       | Yes      | Yes  | Yes  | Yes     |
| Screenshots and recordings of a region or monitor | Yes      | Yes  | Yes  | Yes     |
| Screenshots and recordings of a window            | Yes      | No   | Yes  | Yes     |
| Layout switcher widget                            | Yes      | No   | Yes  | Yes     |
| OkShell's [screen share picker](/screensharing)   | Yes      | Yes  | Yes  | Yes     |
| Screen sharing in the privacy widget              | Yes      | Yes  | No   | No      |

Options that aren't available on your compositor are hidden.

The screen share picker has to be [set up](/screensharing) first, and what it can share depends on the compositor.

Sway and Umbriel don't report when the screen is being shared, so the privacy widget can't show it there.

On Sway, the layout switcher changes the layout of the whole workspace. If something other than a key binding or OkShell changes the layout, such as `swaymsg`, the widget's icon updates the next time a window or workspace changes.
