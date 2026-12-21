# Custom Themes

You can make your own color schemes. Each one is a YAML file in `~/.config/okshell/themes/`.

## Creating a theme

The easiest way is to start from a theme you like:

1. Go to `Settings` -> `Theme` and select it.
2. Click `Duplicate`. This saves a copy, including any colors you customized, and selects it.
3. Edit the file. The path is shown next to the `Duplicate` button.

Changes show up when you save the file.
Your themes are listed with the built-in ones, and you can share them by sharing the file.

## File format

```yaml
name: My Theme
palette:
  INK: "#101318"
  PAPER: "#EAEFF5"
  CORAL: "#FF7A66"
  MOSS: "#7FB069"
roles:
  surface: INK
  on_surface: PAPER
  primary: CORAL
  secondary: MOSS
base16:
  red: CORAL
  green: MOSS
```

- `name`: What the theme is called in OkShell. Defaults to the file name.
- `palette`: Your colors, with any names you like. The quotes are needed, because `#` starts a comment in YAML.
  The whole palette is used to tint wallpapers and app icons, including colors that no role uses.
- `roles`: Which color to use where. All other colors are worked out from these.
  `primary`, `surface` and `on_surface` are required.
  The others are `secondary`, `tertiary`, `error`, `on_surface_variant`, `outline` and `outline_variant`.
- `base16`: Colors for terminals and other programs, passed on by Matugen.
  They are `red`, `orange`, `yellow`, `green`, `cyan`, `blue`, `purple` and `brown`.
- `container_tint`: Optional. A palette color whose hue is used for cards and panels.
  Useful when `surface` has no hue of its own, like pure black.

Roles and base16 colors you leave out use a similar one instead.
Whether the theme is light or dark depends on which of `surface` and `on_surface` is brighter.

## Selecting a theme in the config

Use `custom:` and the file name without `.yaml`:

```yaml
theme:
  theme: custom:my-theme
```

## If something is wrong

Problems with theme files are written to the log.
Colors that can't be used are skipped.
If the file can't be read at all, OkShell keeps using the last version that worked, or the default colors after a restart.
