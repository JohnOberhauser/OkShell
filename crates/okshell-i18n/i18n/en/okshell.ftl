# OkShell English (fallback) translations.
#
# Every message used anywhere in OkShell must exist here. Other languages
# may leave messages out; missing ones fall back to these.

## Shared

common-settings = Settings
common-change = Change
common-add = Add
common-filter-strength-description = Higher values apply the theme colors more strongly.
common-in-pixels = In pixels.
common-add-widget = Add widget
common-move-up = Move up
common-move-down = Move down
common-remove = Remove
common-in-milliseconds = In milliseconds.
common-back = Back
common-cancel = Cancel
common-done = Done
common-delete = Delete
common-rename = Rename
common-duplicate = Duplicate
common-not-set = Not set
# Dropdown entry for "no font" or "no style sheet".
common-none = (none)
# Where a settings page lives, shown under its title, e.g. "Top bar · Left".
common-breadcrumb = { $parent } · { $child }

## General page

general-page-title = General
general-profiles-section = Profiles
general-profiles-description = Each profile keeps its own configuration.
general-new-profile = New
general-clock-section = Clock
general-24-hour-time = 24-hour time
general-24-hour-time-description = Show 13:00 instead of 1:00 PM.
general-weather-section = Weather
general-location-source = Location source
general-location-source-description = How to determine the location.
general-coordinates = Coordinates
general-city = City
general-units = Units
general-units-description = Units for temperatures and other weather values.
general-profile-active = Active
general-profile-activate = Activate
general-profile-more-actions = More actions
general-delete-profile-confirm = Delete this profile and its configuration?
general-new-profile-dialog-message = Enter new profile name
general-new-profile-dialog-create = Create
general-new-profile-dialog-placeholder = Profile name
general-rename-profile-dialog-message = Rename “{ $name }”
general-rename-profile-dialog-placeholder = New name
general-duplicate-profile-dialog-message = Duplicate “{ $name }” as
# Suggested name for a duplicated profile.
general-duplicate-profile-default-name = { $name } copy
general-profile-error-invalid-name = Profile names can't be empty, start with a dot, or contain slashes.
general-profile-error-already-exists = A profile with that name already exists.
general-profile-error-not-found = That profile no longer exists.
general-profile-error-create = Couldn't create the profile: { $error }
general-profile-error-rename = Couldn't rename the profile: { $error }
general-profile-error-duplicate = Couldn't duplicate the profile: { $error }
general-profile-error-delete = Couldn't delete the profile: { $error }
# Shown briefly before the configured city loads.
general-city-nowhere = Nowhere
general-coordinates-dialog-message = Enter location coordinates
general-coordinates-dialog-latitude = lat
general-coordinates-dialog-longitude = lon
general-city-dialog-message = Enter location details
general-city-dialog-city = City
general-city-dialog-country-code = Country Code

## Theme page

theme-page-title = Theme
theme-color-scheme-section = Color scheme
theme-wallpaper-colors-section = Wallpaper colors
theme-type = Type
theme-type-description = The kind of color scheme generated from the wallpaper.
theme-preference = Preference
theme-preference-description = Which color to build from when the wallpaper has several candidates.
theme-mode = Mode
theme-mode-description = Light or dark.
theme-contrast = Contrast
theme-contrast-description = From -1 (minimum) to 1 (maximum). 0 is the standard contrast.
theme-fonts-section = Fonts
theme-primary-font = Primary
theme-primary-font-description = The main font in OkShell. Available to Matugen as okshell.font.primary.
theme-secondary-font = Secondary
theme-secondary-font-description = Available to Matugen as okshell.font.secondary.
theme-tertiary-font = Tertiary
theme-tertiary-font-description = Available to Matugen as okshell.font.tertiary.
theme-appearance-section = Appearance
theme-widget-corner-radius = Widget corner radius
theme-widget-corner-radius-description = In pixels. Available to Matugen as okshell.sizing.radius_widget.
theme-window-corner-radius = Window corner radius
theme-window-corner-radius-description = In pixels. Available to Matugen as okshell.sizing.radius_window.
theme-border-width = Border width
theme-border-width-description = In pixels. Available to Matugen as okshell.sizing.border_width.
theme-opacity = Opacity
theme-opacity-description = Of OkShell's layers and windows, from 0.5 to 1 (fully opaque). Available to Matugen as okshell.opacity.
theme-icons-section = Icons
theme-shell-icons = Shell icons
theme-shell-icons-description = The icons used in OkShell.
theme-app-icons = App icons
theme-app-icons-description = The icons used to represent apps.
theme-app-icon-filter-section = App icon filter
theme-icon-theme-filter = Theme filter
theme-icon-theme-filter-description = Tint app icons to match a static color scheme.
theme-filter-strength = Filter strength
theme-monochrome-strength = Monochrome strength
theme-monochrome-strength-description = Higher values remove more of the icons' own color.
theme-icon-contrast-description = Above 1 adds contrast, below 1 reduces it.
theme-custom-css-section = Custom CSS
theme-style-sheet = Style sheet
theme-style-sheet-description = Put custom style sheets in ~/.config/okshell/styles/.
theme-wallpaper-colors-description = How colors are picked from your wallpaper.
theme-wallpaper-colors-inactive-description = Only used by the Wallpaper color scheme. Select it above to change these.

## Wallpaper page

wallpaper-page-title = Wallpaper
wallpaper-folder = Folder
wallpaper-content-fit = Content fit
wallpaper-content-fit-description = How the wallpaper fills the screen.
wallpaper-wallpapers-section = Wallpapers
wallpaper-search-placeholder = Search
wallpaper-theme-filter-section = Theme filter
wallpaper-theme-filter = Theme filter
wallpaper-theme-filter-description = Tint the wallpaper to match a static color scheme. Wallpaper transitions may take longer with this on.
wallpaper-filter-strength = Filter strength
wallpaper-choose-folder-dialog-title = Choose Wallpaper Directory

## Bar page

bar-show-or-hide = Show or hide
bar-show-or-hide-description = Toggle the bar on the focused monitor. You can also do this from the command line with okshellctl bar.
bar-reveal-by-default = Reveal by default
bar-reveal-by-default-description = Show the bar when OkShell first starts.
bar-frame-section = Frame
bar-draw-frame = Draw frame
bar-outer-gap = Outer gap
bar-outer-gap-description = Space between the bars and the screen edges, and between bars, in pixels. Only used when the frame isn't drawn.
bar-inner-gap = Inner gap
bar-inner-gap-description = Space between the bars and the menus, in pixels. Only used when the frame isn't drawn.
bar-monitors = Monitors
bar-monitors-description = Monitors to show the frame on. If empty, the frame shows on all monitors.
bar-all-monitors = All monitors
bar-add-monitor = Add monitor
bar-frame-page-title = Frame
bar-page-title = Bar
bar-tab-top = Top
bar-tab-left = Left
bar-tab-right = Right
bar-tab-bottom = Bottom
bar-top-bar = Top bar
bar-bottom-bar = Bottom bar
bar-left-bar = Left bar
bar-right-bar = Right bar
bar-minimum-height = Minimum height
bar-minimum-width = Minimum width
# Sections of a bar. Horizontal bars use left, center and right; vertical
# bars use top, center and bottom.
bar-section-left = Left
bar-section-center = Center
bar-section-right = Right
bar-section-top = Top
bar-section-bottom = Bottom

## Bar page: bar toggle widget

bar-toggle-button = Toggle
bar-toggle-action = Action
bar-toggle-action-description = What happens when you click the button. Applies to the focused monitor.
bar-toggle-skip-bars-hidden-by-default = Skip bars hidden by default
bar-toggle-skip-bars-hidden-by-default-description = Leave bars with Reveal by default turned off alone. Only applies to the all-bars actions.

## Bar page: audio visualizer widget

bar-cava-appearance-section = Appearance
bar-cava-style = Style
bar-cava-fill-waveform = Fill waveform
bar-cava-fill-waveform-description = Only applies to the waveform style.
bar-cava-bars-section = Bars
bar-cava-bar-width = Bar width
bar-cava-flip-bar-order = Flip bar order
bar-cava-mirror = Mirror
bar-cava-audio-processing-section = Audio processing
bar-cava-auto-sensitivity = Auto sensitivity
bar-cava-stereo = Stereo
bar-cava-noise-reduction = Noise reduction
bar-cava-noise-reduction-description = Higher is smoother but slower to react.
bar-cava-monstercat = Monstercat
bar-cava-monstercat-description = Smooths neighboring bars. 0 turns it off.
bar-cava-waves = Waves
bar-cava-waves-description = Wave-style smoothing. 0 turns it off.
bar-cava-low-cutoff = Low cutoff
bar-cava-low-cutoff-description = Lowest frequency shown, in Hz.
bar-cava-high-cutoff = High cutoff
bar-cava-high-cutoff-description = Highest frequency shown, in Hz.

## Bar page: Hyprland workspaces widget

bar-workspaces-font = Font
bar-workspaces-font-description = Show workspace numbers or letters in this font. (none) shows icons.
bar-workspaces-use-letters = Use letters
bar-workspaces-use-letters-description = Show a, b, c… instead of 1, 2, 3…

## Bar page: quick settings widget

bar-quick-settings-icon = Icon
bar-quick-settings-icon-description = Shown on the quick settings button in the bar.

## Menus page

menus-expansion-section = Expansion
menus-left-menu = Left menu
menus-left-menu-description = How the left menu expands vertically.
menus-right-menu = Right menu
menus-right-menu-description = How the right menu expands vertically.
menus-layout-section = Layout
menus-position = Position
menus-position-description = Where this menu opens.
menus-minimum-width = Minimum width
menus-page-title = Menus
menus-widgets-section = Widgets
menus-quick-settings = Quick Settings
menus-clock = Clock
menus-clipboard = Clipboard
menus-screenshot = Screenshot
menus-notifications = Notifications
menus-app-launcher = App Launcher
menus-wallpaper = Wallpaper
menus-screen-share = Screen Share
# Title of a menu's settings page, e.g. "Clock menu".
menus-menu-page-title = { $menu } menu

## Menus page: animation

menus-animation-section = Animation
menus-animation = Animation
menus-animation-description = Style, easing and timing for opening, closing and resizing menus.
menus-animation-style-section = Style
menus-animation-style = Animation style
menus-animation-style-description = How menus appear and disappear.
menus-animation-bounce-strength = Bounce strength
menus-animation-bounce-strength-description = How strong the Back, Elastic, Bounce and Spring ease types are, in percent. 0 removes the bounce, 100 is the full effect.
menus-animation-animate-content-resizing = Animate content resizing
menus-animation-animate-content-resizing-description = Also animate size changes caused by a menu's own content, like lists expanding or search results filtering.
menus-animation-opening-section = Opening
menus-animation-ease = Ease
menus-animation-opening-ease-description = Which end of the animation is slow when a menu opens.
menus-animation-ease-type = Ease type
menus-animation-ease-type-description = The shape of the curve. Back, Elastic and Spring overshoot. Bounce bounces into place.
menus-animation-duration = Duration
menus-animation-closing-section = Closing
menus-animation-closing-ease-description = Which end of the animation is slow when a menu closes.
menus-animation-resizing-section = Resizing
menus-animation-resizing-ease-description = Which end of the animation is slow when a menu changes size, like when switching between menus in the same position.
menus-animation-crossfade-duration = Crossfade duration
menus-animation-crossfade-duration-description = How long menus crossfade when switching between menus in the same position, in milliseconds.
menus-animation-page-title = Animation

## Menus page: container widget

menus-container-layout-section = Layout
menus-container-orientation = Orientation
menus-container-orientation-description = Whether widgets are placed side by side or stacked.
menus-container-spacing = Spacing
menus-container-spacing-description = Space between widgets, in pixels.
menus-container-minimum-width = Minimum width
menus-container-horizontal = Horizontal
menus-container-vertical = Vertical

## Menus page: spacer widget

menus-spacer-size = Size

## Menus page: quick actions widget

menus-quick-actions-section = Actions
menus-quick-actions-add-action = Add action

## Notifications page

notifications-page-title = Notifications
notifications-popups-section = Popups
notifications-position = Position
notifications-position-description = Where popup notifications appear.
notifications-margin = Margin
notifications-margin-description = Space around the popups, in pixels.
notifications-blocked-apps-section = Blocked apps
notifications-blocked-apps-description = Notifications from apps whose name matches a pattern are blocked. Use * to match any text, for example discord* or *updater.
notifications-no-apps-blocked = No apps blocked
notifications-block-dialog-message = Block notifications from apps matching
notifications-block-dialog-placeholder = App name or pattern

## Night light page

night-light-page-title = Night Light
night-light-color-temperature-section = Color temperature
night-light-default-temperature = Default temperature
night-light-default-temperature-description = Kelvin, used while the night light is off. 6600 leaves colors unchanged.
night-light-night-temperature = Night temperature
night-light-night-temperature-description = Kelvin, used while the night light is on. Lower values are warmer.
night-light-schedule-section = Schedule
night-light-automatic-schedule = Automatic schedule
night-light-automatic-schedule-description = Turn the night light on and off at set times. You can still toggle it yourself in between.
night-light-turn-on = Turn on
night-light-turn-on-description = 24-hour time the night light turns on.
night-light-turn-off = Turn off
night-light-turn-off-description = 24-hour time the night light turns off. Can be earlier than the on time, for overnight.
