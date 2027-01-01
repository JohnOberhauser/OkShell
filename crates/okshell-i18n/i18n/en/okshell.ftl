# OkShell English (fallback) translations.
#
# Every message used anywhere in OkShell must exist here. Other languages
# may leave messages out; missing ones fall back to these.

## Shared

common-settings = Settings
common-change = Change
common-reset = Reset
common-add = Add
common-filter-strength-description = Higher values apply the theme colors more strongly.
common-in-pixels = In pixels.
common-add-widget = Add widget
common-drag-to-reorder = Drag to reorder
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
common-search = Search
common-clear-all = Clear all
common-empty = Empty
common-connect = Connect
common-disconnect = Disconnect
common-all = All
common-monitor = Monitor
common-window = Window
common-area = Area
common-retry = Retry

## General page

general-page-title = General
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
general-captures-section = Screenshots & recordings
general-screenshot-folder = Screenshot folder
general-recording-folder = Recording folder
general-choose-screenshot-folder = Choose screenshot folder
general-choose-recording-folder = Choose recording folder
# Shown briefly before the configured city loads.
general-city-nowhere = Nowhere
general-coordinates-dialog-message = Enter location coordinates
general-coordinates-dialog-latitude = lat
general-coordinates-dialog-longitude = lon
general-city-dialog-message = Enter location details
general-city-dialog-city = City
general-city-dialog-country-code = Country Code

## Profiles page

profiles-page-title = Profiles
profiles-description = Each profile keeps its own configuration.
profiles-new = New
profiles-active = Active
profiles-activate = Activate
profiles-more-actions = More actions
profiles-delete-confirm = Delete this profile and its configuration?
profiles-new-dialog-message = Enter new profile name
profiles-new-dialog-create = Create
profiles-new-dialog-placeholder = Profile name
profiles-rename-dialog-message = Rename “{ $name }”
profiles-rename-dialog-placeholder = New name
profiles-duplicate-dialog-message = Duplicate “{ $name }” as
# Suggested name for a duplicated profile.
profiles-duplicate-default-name = { $name } copy
profiles-error-invalid-name = Profile names can't be empty, start with a dot, or contain slashes.
profiles-error-already-exists = A profile with that name already exists.
profiles-error-not-found = That profile no longer exists.
profiles-error-create = Couldn't create the profile: { $error }
profiles-error-rename = Couldn't rename the profile: { $error }
profiles-error-duplicate = Couldn't duplicate the profile: { $error }
profiles-error-delete = Couldn't delete the profile: { $error }

## Theme page

theme-page-title = Theme
theme-color-scheme-section = Color scheme
theme-customize-colors = Customize colors
theme-customize-colors-description = Choose which of this scheme's colors are used where.
theme-customize-colors-unavailable = Default and Wallpaper have no fixed set of colors to choose from.
# Tooltip of the icon that marks the user's own color schemes.
theme-custom-tooltip = Your own scheme
theme-create = Make your own
theme-create-description = Start a new scheme, or a copy of the selected one.
theme-create-failed = The new scheme couldn't be saved. See the log for details.
theme-create-new = New
# The name a new color scheme starts with.
theme-new-name = My scheme
# The name of a duplicated color scheme. $name is the original's name.
theme-duplicate-name = { $name } copy
theme-editor-title = Edit color scheme
theme-editor-description = Change this scheme's colors and where they are used.
theme-editor-name = Name
# $path is the scheme's file, e.g. "~/.config/okshell/themes/dracula-copy.yaml".
theme-editor-file = Saved in { $path }
theme-editor-save-failed = The change couldn't be saved: { $error }
theme-editor-palette = Palette
theme-editor-palette-note = Wallpapers and app icons are tinted with the whole palette, including colors that aren't used below.
theme-editor-add-color = Add color
theme-editor-edit-color = Edit color
theme-editor-hex = Hex
theme-editor-invalid-hex = Enter a color as six hex digits, like #1E1E2E.
theme-editor-name-empty = Enter a name for the color.
theme-editor-name-taken = Another color already has this name.
theme-editor-unused = Not used
theme-editor-delete-color = Delete color
# $uses lists what uses the color, e.g. "Primary, Blue".
theme-editor-delete-color-used = Used by { $uses }. To delete this color, choose another one for these first.
theme-editor-roles = Roles
theme-editor-base16 = Base16 colors
theme-editor-base16-note = For terminals and other programs themed by Matugen.
theme-editor-delete = Delete scheme
theme-editor-delete-confirm = Delete this scheme and its file?
theme-editor-delete-failed = The scheme couldn't be deleted: { $error }
theme-container-tint = Container tint
theme-container-tint-description = Gives cards and panels the hue of another color. Useful when the surface has none, like pure black.
theme-container-tint-none = Same as surface
theme-hue-red = Red
theme-hue-orange = Orange
theme-hue-yellow = Yellow
theme-hue-green = Green
theme-hue-cyan = Cyan
theme-hue-blue = Blue
theme-hue-purple = Purple
theme-hue-brown = Brown
theme-colors-note = All other colors, such as containers and text on buttons, are worked out from these.
theme-colors-reset-all = Reset all
theme-colors-default = Default
# $color and $default are color names, e.g. "Sky (default: Lavender)".
theme-colors-customized = { $color } (default: { $default })
theme-role-primary = Primary
theme-role-primary-description = The main accent color.
theme-role-secondary = Secondary
theme-role-secondary-description = The second accent color.
theme-role-tertiary = Tertiary
theme-role-tertiary-description = The third accent color.
theme-role-error = Error
theme-role-error-description = Errors and warnings.
theme-role-surface = Surface
theme-role-surface-description = The main background. Cards and panels are shades of it.
theme-role-on-surface = On surface
theme-role-on-surface-description = The main text color.
theme-role-on-surface-variant = On surface variant
theme-role-on-surface-variant-description = Secondary text and icons.
theme-role-outline = Outline
theme-role-outline-description = Borders.
theme-role-outline-variant = Outline variant
theme-role-outline-variant-description = Subtler borders and dividers.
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
theme-icon-theme-filter-description = Tint app icons, and the icons and pictures on notifications, to match a static color scheme.
theme-filter-strength = Filter strength
theme-monochrome-strength = Monochrome strength
theme-monochrome-strength-description = Higher values remove more of the icons' own color.
theme-icon-contrast-description = Above 1 adds contrast, below 1 reduces it.
theme-user-picture-section = User picture
theme-user-picture-filter = Theme filter
theme-user-picture-filter-description = Tint your picture to match a static color scheme.
theme-custom-css-section = Custom CSS
theme-style-sheet = Style sheet
theme-style-sheet-description = Put custom style sheets in ~/.config/okshell/styles/.
theme-wallpaper-colors-description = How colors are picked from your wallpaper.
# "matugen" is the name of a program.
theme-wallpaper-colors-needs-matugen = Install matugen to use colors from your wallpaper. Until then, the Wallpaper color scheme uses the default colors.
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
wallpaper-theme-filter-description = Tint the wallpaper to match a static color scheme. Wallpaper transitions may take longer with this on, and animated wallpapers start to play once a tinted copy is saved.
wallpaper-filter-strength = Filter strength
wallpaper-cycle-section = Cycle wallpapers
wallpaper-cycle = Cycle wallpapers
wallpaper-cycle-description = Automatically switch between the wallpapers in the folder.
wallpaper-cycle-interval = Change every
wallpaper-cycle-interval-description = Time between wallpapers. Choosing one yourself restarts the wait.
wallpaper-cycle-order = Order
wallpaper-cycle-order-description = Go through the wallpapers by file name or pick them at random.
wallpaper-choose-folder-dialog-title = Choose Wallpaper Directory

## Bar page

bar-show-or-hide = Show or hide
bar-show-or-hide-description = Toggle the bar on the focused monitor. You can also do this from the command line with okshellctl bar.
bar-reveal-by-default = Reveal by default
bar-reveal-by-default-description = Show the bar when OkShell first starts.
bar-style = Style
bar-style-description = Solid draws one bar across the whole edge. Sections draws each group of widgets separately, as notches in the frame or as islands when the frame isn't drawn.
bar-style-solid = Solid
bar-style-sections = Sections
bar-frame-section = Frame
bar-draw-frame = Draw frame
bar-outer-gap = Outer gap
bar-outer-gap-description = Space between the bars and the screen edges, and between bars, in pixels. Only used when the frame isn't drawn.
bar-inner-gap = Inner gap
bar-inner-gap-description = Space between the bars and the menus, in pixels. Only used when the frame isn't drawn.
bar-edge-thickness = Edge thickness
bar-edge-thickness-description = Thickness of the frame between the notches of bars with the Sections style, in pixels. Only used when the frame is drawn.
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

## Bar page: mouse clicks of a widget

bar-click-section = Mouse clicks
bar-click-left = Left click
bar-click-middle = Middle click
bar-click-right = Right click
bar-click-command = Command
bar-click-command-placeholder = Shell command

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

## Bar page: workspaces widget

bar-workspaces-font = Font
bar-workspaces-font-description = Show workspace numbers or letters in this font. (none) shows icons.
bar-workspaces-use-letters = Use letters
bar-workspaces-use-letters-description = Show a, b, c… instead of 1, 2, 3…
bar-workspaces-all-monitors = Show all monitors
bar-workspaces-all-monitors-description = Include workspaces on other monitors, separated by a divider

## Bar page: quick settings widget

bar-quick-settings-icon = Icon
bar-quick-settings-icon-description = Shown on the quick settings button in the bar.

## Network usage widget (bar and menu)

network-usage-max-speed = Maximum speed
network-usage-max-speed-description = Speed at which the indicator is full, in Mbit/s. The scale is logarithmic, so slow traffic still shows.

## Bar page: notifications widget

bar-notifications-show-alert-dot = Show alert dot
bar-notifications-show-alert-dot-description = Show a red dot on the icon while there are notifications.

## Bar page: privacy widget

bar-privacy-microphone = Show microphone use
bar-privacy-camera = Show camera use
bar-privacy-screen = Show screen capture

## Bar page: tray widget

bar-tray-always-expanded = Always expanded
bar-tray-always-expanded-description = Always show the tray items and hide the tray button.
bar-tray-reverse-expand-direction = Reverse expand direction
bar-tray-reverse-expand-direction-description = Expand tray items to the left (or upward on vertical bars) instead of to the right (or downward).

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
menus-spacing = Spacing
menus-spacing-description = Space between widgets, in pixels.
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
menus-network = Network
menus-bluetooth = Bluetooth
menus-audio-output = Audio Output
menus-audio-input = Audio Input
menus-battery = Battery
menus-system-info = System Info
menus-media = Media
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

## Spacer widget (bar and menu)

menus-spacer-size = Size
menus-always-expanded = Always expanded
menus-always-expanded-description = Always show the full list and hide the expand button
menus-usage-details = Details
menus-usage-details-description = Show the current values as text
menus-usage-bars = Bars
menus-usage-bars-description = Show the current usage as bars
menus-usage-graph = Graph
menus-usage-graph-description = Show a graph of the last few minutes
menus-usage-min-height = Minimum height
menus-usage-min-height-description = Minimum height of the widget in pixels. The graph fills the free space
menus-list-expand = Expand vertically
menus-list-expand-description = Let the list take up the free height in the menu
menus-list-min-height = Minimum height
menus-list-min-height-description = Minimum height of the list in pixels when it doesn't expand vertically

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
notifications-max-popups = Maximum popups
notifications-max-popups-description = The most popups shown at once. Popups from the same app are grouped into one.
notifications-blocked-apps-section = Blocked apps
notifications-blocked-apps-description = Notifications from apps whose name matches a pattern are blocked. Use * to match any text, for example discord* or *updater.
notifications-no-apps-blocked = No apps blocked
notifications-block-dialog-message = Block notifications from apps matching
notifications-block-dialog-placeholder = App name or pattern

## Alert sounds page

alert-sounds-page-title = Alert sounds
alert-sounds-enabled = Play sounds
alert-sounds-volume-change = Volume change
alert-sounds-battery-low = Battery low
alert-sounds-power-plugged = Charger plugged in
alert-sounds-power-unplugged = Charger unplugged
alert-sounds-screenshot = Screenshot
alert-sounds-timer = Alarms and timers
# Shown in place of a file name when no custom sound file is chosen.
alert-sounds-built-in = Built-in sound
alert-sounds-file-dialog-title = Choose Sound
alert-sounds-file-filter = Sounds
alert-sounds-file-failed = That file can't be played. Choose an Ogg Vorbis, MP3, FLAC, or WAV file.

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

## Idle page

idle-page-title = Idle
idle-conflict = Another program, such as hypridle, is already managing idle. Stop it so they don't both act.
idle-enabled = Manage idle
idle-enabled-description = Use OkShell instead of a program like hypridle. Also locks before sleep, and lets apps such as video players keep the screen from locking.
idle-when-idle-section = When idle
idle-lock = Lock automatically
idle-lock-description = Lock the session when there is no input.
idle-lock-after = Lock after
idle-lock-after-description = Minutes without input.
idle-suspend = Suspend when locked
idle-suspend-description = Suspend when there is no input on the lock screen, however it was locked.
idle-suspend-after = Suspend after
idle-suspend-after-description = Minutes without input, counted from when the session was locked.

## Removable disks page

removable-disks-page-title = Removable disks
removable-disks-automount = Mount automatically
removable-disks-automount-description = Mount removable disks as soon as they are plugged in.
removable-disks-notify-added = Notify when connected
removable-disks-notify-added-description = Show a notification when a removable disk is plugged in.
removable-disks-notify-mounted = Notify when mounted
removable-disks-notify-mounted-description = Show a notification with a button to open the disk in your file manager.
removable-disks-notify-unmounted = Notify when unmounted
removable-disks-notify-unmounted-description = Show a notification when a removable disk can be safely removed.

## Network page

network-page-title = Network
# Sidebar heading above the pages that change the system, not OkShell itself.
settings-system-group = System
network-settings-status-section = Status
network-settings-ipv4 = IPv4 address
network-settings-ipv6 = IPv6 address
network-settings-gateway = Gateway
network-settings-dns = DNS
network-settings-mac = MAC address
network-settings-speed = Link speed
network-settings-speed-value = { $speed } Mbit/s
network-settings-saved-section = Saved networks
network-settings-no-saved = No saved networks
network-settings-connected = Connected
network-settings-wireguard-section = WireGuard
network-settings-no-wireguard = No WireGuard connections
network-settings-import-failed = That file couldn't be imported.
network-settings-advanced = Advanced settings
network-settings-advanced-description = Opens NetworkManager's connection editor.
network-settings-advanced-open = Open
network-settings-autoconnect = Connect automatically
network-settings-autoconnect-description = Connect to this network whenever it's available.
network-settings-change-password = Change password
network-settings-new-password = New password
network-settings-save-password = Save
network-settings-password-saved = Saved. It's used the next time this network connects.
network-settings-password-failed = The password couldn't be saved. Wi-Fi passwords usually have 8 to 63 characters.
network-settings-forget = Forget
network-settings-forget-confirm = Forget this network?
network-settings-load-failed = This network's settings couldn't be loaded.
network-settings-save-failed = The change couldn't be saved.
network-settings-forget-failed = This network couldn't be removed.

## Bluetooth page

bluetooth-settings-unavailable = No Bluetooth adapter found
bluetooth-settings-this-pc-section = This PC
bluetooth-settings-pc-name = Name
bluetooth-settings-pc-name-description = What other devices see. Leave empty to use the default name.
bluetooth-settings-discoverable = Discoverable
bluetooth-settings-discoverable-description = Lets other devices find this PC for a few minutes.
bluetooth-settings-devices-section = Paired devices
bluetooth-settings-devices-note = Pair new devices from the Bluetooth menu.
bluetooth-settings-connected = Connected
# $battery is a percentage.
bluetooth-settings-connected-battery = Connected, { $battery }%
bluetooth-settings-blocked = Blocked
bluetooth-settings-device-name = Name
bluetooth-settings-device-name-description = Leave empty to use the device's own name.
bluetooth-settings-save = Save
bluetooth-settings-trusted = Connect without asking
bluetooth-settings-trusted-description = Let this device connect by itself.
bluetooth-settings-wake = Wake from suspend
bluetooth-settings-wake-description = Let this device wake this PC.
bluetooth-settings-block = Block
bluetooth-settings-block-description = Disconnect this device and ignore it.
bluetooth-settings-address = Address
bluetooth-settings-battery = Battery
bluetooth-settings-battery-value = { $battery }%
bluetooth-settings-type = Type
bluetooth-settings-type-headphones = Headphones
bluetooth-settings-type-speaker = Speaker
bluetooth-settings-type-phone = Phone
bluetooth-settings-type-computer = Computer
bluetooth-settings-type-keyboard = Keyboard
bluetooth-settings-type-mouse = Mouse
bluetooth-settings-type-gamepad = Game controller
bluetooth-settings-type-tablet = Drawing tablet
bluetooth-settings-type-printer = Printer
bluetooth-settings-forget = Forget
bluetooth-settings-forget-confirm = Forget this device?
bluetooth-settings-failed = The change couldn't be made.

## Sound page

sound-settings-title = Sound
sound-settings-output-section = Output
sound-settings-input-section = Input
sound-settings-device = Device
sound-settings-volume = Volume
sound-settings-mute = Mute
sound-settings-unmute = Unmute
sound-settings-balance = Balance
sound-settings-left = Left
sound-settings-right = Right
# The connector or part of a device that's used, e.g. speakers or headphones.
sound-settings-port = Port
sound-settings-playing-section = Playing
sound-settings-nothing-playing = Nothing is playing
sound-settings-recording-section = Using the microphone
sound-settings-modes-section = Device modes
sound-settings-mode-failed = The mode couldn't be changed.

## User page

user-settings-title = User
user-settings-unavailable = AccountsService isn't available, so these can't be changed.
user-settings-picture = Picture
user-settings-picture-description = Shown in OkShell and on login screens that support it.
user-settings-picture-choose = Choose
user-settings-picture-remove = Remove
user-settings-picture-dialog-title = Choose a picture
user-settings-picture-filter = Images
user-settings-name = Full name
user-settings-name-description = Leave empty to use the username, { $username }.
user-settings-save = Save
# Replaces "Save" on the button once the name is saved.
user-settings-saved = Saved
user-settings-failed = The change couldn't be made.

## About page

about-page-title = About
about-version = OkShell version
about-os = Operating system
about-kernel = Kernel
about-compositor = Compositor
about-cpu = Processor
about-gpu = Graphics
about-memory = Memory
about-copy = Copy
# Replaces "Copy" on the button for a moment.
about-copied = Copied

## Settings: Power page

power-settings-title = Power
power-settings-profile-section = Power profile
power-settings-profile = Profile
power-settings-profile-failed = The power profile couldn't be changed.
power-settings-degraded-lap = Performance is reduced because the computer seems to be on your lap.
power-settings-degraded-heat = Performance is reduced because the computer is close to overheating.
power-settings-degraded = Performance is reduced right now.
power-settings-battery-section = Battery
power-settings-limit-failed = The charge limit couldn't be changed.
power-settings-health = Health
power-settings-health-value = { $percent }% of its original capacity
power-settings-cycles = Charge cycles
# A row about one of several batteries, e.g. "Health (BAT0)".
power-settings-row-for-battery = { $title } ({ $battery })

## Power actions (bar buttons and quick actions)

power-logout-confirm = Are you sure you want to log out?
power-logout = Logout
power-reboot-confirm = Are you sure you want to reboot?
power-reboot = Reboot
power-shutdown-confirm = Are you sure you want to shutdown?
power-shutdown = Shutdown

## Bar: Dock

dock-pin = Pin to dock
dock-unpin = Unpin
dock-launch = Launch
dock-move-focused = Move focused
dock-close-focused = Close Focused
dock-quit = Quit
# Workspace number or name, shown in a dock item's menu.
dock-workspace-address = Workspace address: { $address }

## Bar: Layout switcher

# Heading of the layout switcher's popup.
layout-switcher-title = Layout
layout-dwindle = Dwindle
layout-master = Master
layout-scrolling = Scrolling
layout-monocle = Monocle
layout-stacking = Stacking
# Windows side by side.
layout-splith = Split Horizontal
# Windows above each other.
layout-splitv = Split Vertical
layout-tabbed = Tabbed

## Bar: Removable disks

# Section heading for one disk in the removable disks menu, e.g. "SANDISK (32.0 GB)".
removable-disk-heading = { $label } ({ $size })
removable-disk-mount = Mount
removable-disk-unmount = Unmount
removable-disk-open = Open in file manager
# Shown in place of the actions while a mount or unmount is in progress.
removable-disk-working = Working…
removable-disk-mount-failed = Could not mount { $label }
removable-disk-unmount-failed = Could not unmount { $label }
removable-disk-open-failed = Could not open { $label }
removable-disk-added-summary = Removable disk connected
# e.g. "SANDISK (32.0 GB)"
removable-disk-added-body = { $label } ({ $size })
removable-disk-mounted-summary = Removable disk mounted
removable-disk-mounted-body = { $label } is mounted at { $path }
removable-disk-unmounted-summary = Removable disk unmounted
removable-disk-unmounted-body = { $label } can now be safely removed.

## App launcher menu

app-launcher-hide = Hide
app-launcher-unhide = Unhide
app-launcher-pin = Pin to dock
app-launcher-unpin = Unpin from dock

## Bluetooth menu widget

bluetooth-disabled = Bluetooth Disabled
bluetooth-paired-devices = Paired Devices
bluetooth-no-paired-devices = No Paired Devices
bluetooth-discovered-devices = Discovered Devices
bluetooth-no-devices-found = No Devices Found
bluetooth-connecting = Connecting…
bluetooth-disconnecting = Disconnecting…
bluetooth-pair = Pair
bluetooth-pairing = Pairing…
bluetooth-forget = Forget
bluetooth-forgetting = Forgetting…
bluetooth-open-settings = Bluetooth settings
sound-open-settings = Sound settings
audio-output-devices = Output Devices
# Heading above the volume of each app that's playing.
audio-output-apps = Apps
audio-input-devices = Input Devices
bluetooth-error-pairing = Couldn't pair with this device
bluetooth-error-pairing-canceled = Pairing was canceled
bluetooth-error-pairing-refused = Pairing failed. Check the code and try again.
bluetooth-error-connecting = Couldn't connect to this device
bluetooth-error-connecting-refused = The device refused. Try forgetting it and pairing again.
bluetooth-error-no-response = No response. Make sure the device is on and nearby.
bluetooth-error-disconnecting = Couldn't disconnect this device
bluetooth-error-forgetting = Couldn't forget this device

## Bluetooth pairing dialog

# $name is the other device's name.
bluetooth-pairing-title = Pair with { $name }?
bluetooth-pairing-unknown-device = unknown device
bluetooth-pairing-compare = Only continue if the device shows the same code.
bluetooth-pairing-authorize = This device wants to pair with your PC.
bluetooth-pairing-enter = Enter the device's code. It's on its screen or in its manual, and is often 0000 or 1234.
bluetooth-pairing-type-on-device = Type this code on the device, then press Enter there.
bluetooth-pairing-invalid-code = That code isn't valid
bluetooth-pairing-allow-title = Let { $name } connect?
bluetooth-pairing-allow = This device is set to ask before it connects.
bluetooth-pairing-allow-button = Allow

## Clipboard menu

clipboard-history-title = Clipboard History

## Network menu widget

network-password = Password
network-error-connecting = Error Connecting
network-no-connection = No Connection
network-active-network = Active Network
network-open-settings = Network settings
network-wireguard-connections = Wireguard Connections
network-import-from-file = Import from file
network-no-wireguard-connections = No Available WG Connections
network-available-networks = Available Networks
network-no-available-networks = No Available Networks
network-scanning = Scanning…
network-not-connected = Not Connected
network-disabled = Networking Off
network-wireguard-delete-confirm = Are you sure you want to delete { $name }?
network-wireguard-file-filter = WireGuard Config (*.conf)
network-wireguard-import-dialog-title = Select WireGuard Config
network-wireguard-import-dialog-open = Open

## Notifications menu

notification-history-title = Notification History

## Power profile menu widget

power-profile-title = Power Profile
power-profile-current = Power Profile: { $profile }

## Screen record menu widget

screen-record-title = Screen Record
screen-record-recording-screen = Recording screen…
# Shown next to a countdown (e.g. 00:03) while the start delay runs.
screen-record-starting-in = Recording starts in…
screen-record-stop = Stop
# Shown after Stop while the file is finalised (e.g. converted to GIF).
screen-record-saving = Saving recording…
# Title of the format row; the options below it use screen-record-format-option-*.
screen-record-format-mp4 = Format: MP4
screen-record-format-gif = Format: GIF
screen-record-format-option-mp4 = MP4
screen-record-format-option-gif = GIF (no audio)
screen-record-no-speaker-audio = No speaker audio
screen-record-no-microphone = No microphone
screen-record-saved = Recording saved

## Screen share menu

screenshare-choose-what-to-share = Choose what to share
screenshare-workspace = Workspace

## Screenshot menu widget

screenshot-menu-title = Screenshot
screenshot-menu-repeat-last-area = Repeat last area
screenshot-menu-show-cursor = Show cursor
# Title of the save row; the options below it use screenshot-menu-save-option-*.
screenshot-menu-save-file-and-clipboard = Save: File & clipboard
screenshot-menu-save-file = Save: File
screenshot-menu-save-clipboard = Save: Clipboard
screenshot-menu-save-option-file-and-clipboard = File & clipboard
screenshot-menu-save-option-file = File
screenshot-menu-save-option-clipboard = Clipboard
screenshot-menu-delay-option = { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
# Title of the delay row; the options below it use screenshot-menu-delay-option.
screenshot-menu-delay = Delay: { $seconds ->
    [one] { $seconds } second
   *[other] { $seconds } seconds
}
screenshot-saved-and-copied = Screenshot saved & copied
screenshot-saved = Screenshot saved
screenshot-copied = Screenshot copied to clipboard

## System info menu widgets

sysinfo-cpu = CPU
sysinfo-usage = Usage:
sysinfo-avg = Avg:
sysinfo-temp = Temp:
sysinfo-max = Max:
sysinfo-disks = Disks
sysinfo-total = Total:
sysinfo-used = Used:
sysinfo-free = Free:
sysinfo-memory = Memory
sysinfo-gpu = GPU
sysinfo-gpu-clock = Clock:
sysinfo-gpu-power = Power:
sysinfo-gpu-vram = VRAM:
# Shown instead of the usage while the GPU is powered down to save energy.
sysinfo-gpu-asleep = Asleep
sysinfo-network = Network
sysinfo-download = Download:
sysinfo-upload = Upload:
# Below the network graph, followed by the highest download and upload speed in the graph.
sysinfo-graph-peak = Peak:
sysinfo-processes = Processes
sysinfo-processes-tree = Show as tree
# Stops and restarts updating the process list.
sysinfo-processes-pause = Pause updates
sysinfo-processes-resume = Resume updates
sysinfo-processes-none-found = No processes found
# Column headers of the process list, next to sysinfo-cpu and sysinfo-memory. Also used
# on the page of a single process.
sysinfo-process-name = Name
# Process ID.
sysinfo-process-pid = PID
sysinfo-process-user = User
sysinfo-process-command = Command
# The page of a single process.
sysinfo-process-parent = Parent
sysinfo-process-state = State
sysinfo-process-started = Started
sysinfo-process-state-running = Running
sysinfo-process-state-sleeping = Sleeping
sysinfo-process-state-waiting-for-disk = Waiting for disk
sysinfo-process-state-idle = Idle
sysinfo-process-state-paused = Paused
# Ended, but still listed because its parent process hasn't noticed yet.
sysinfo-process-state-zombie = Zombie
sysinfo-process-state-unknown = Unknown
sysinfo-process-terminate = Terminate
sysinfo-process-terminate-description = Ask the process to quit, so it can save and clean up
sysinfo-process-kill = Kill
sysinfo-process-kill-description = End the process immediately
sysinfo-process-kill-confirm = Kill this process? It can't save its work first.
sysinfo-process-send-signal = Send signal
# Options of the signal dropdown, followed by the signal's name, e.g. "Pause (SIGSTOP)".
sysinfo-process-signal-stop = Pause
sysinfo-process-signal-continue = Continue
sysinfo-process-signal-interrupt = Interrupt
sysinfo-process-signal-hangup = Hang up
sysinfo-process-signal-quit = Quit with core dump
sysinfo-process-signal-user1 = User-defined 1
sysinfo-process-signal-user2 = User-defined 2
# $signal is the signal's name, e.g. "SIGTERM".
sysinfo-process-signal-sent = Sent { $signal }
sysinfo-process-signal-failed = Couldn't send { $signal }
sysinfo-process-not-permitted = You don't have permission to control this process
sysinfo-process-ended = This process has ended
sysinfo-process-copy-all = Copy all
sysinfo-process-copy-pid = Copy PID
sysinfo-process-copy-command = Copy full command
sysinfo-process-copy-failed = Couldn't copy to the clipboard
sysinfo-battery = Battery
sysinfo-battery-charge = Charge:
sysinfo-battery-status = Status:
# The battery's wattage: draw while discharging, charge rate while charging,
# and plain power otherwise, e.g. when fully charged.
sysinfo-battery-power-draw = Power draw:
sysinfo-battery-charge-rate = Charge rate:
sysinfo-battery-power = Power:
sysinfo-battery-time-left = Time left:
sysinfo-battery-time-to-full = Until full:
# How much the battery holds compared to when it was new, e.g. "Health: 87%".
sysinfo-battery-health = Health:
sysinfo-battery-charging = Charging
sysinfo-battery-discharging = Discharging
sysinfo-battery-empty = Empty
sysinfo-battery-full = Fully charged
# Plugged in, but held at its current level, e.g. by a charge limit.
sysinfo-battery-not-charging = Not charging
sysinfo-battery-unknown = Unknown
sysinfo-battery-charge-limit = Charge limit
sysinfo-battery-charge-limit-percent = Stops charging at { $percent }% to make the battery last longer
sysinfo-battery-charge-limit-description = Stops charging early to make the battery last longer
# Durations, e.g. "3h 20m" and "45m".
sysinfo-battery-hours-minutes = { $hours }h { $minutes }m
sysinfo-battery-minutes = { $minutes }m

## Privacy bar widget

# $names lists apps, or in privacy-tooltip-screen-names, what is captured.
privacy-tooltip-microphone = Microphone in use
privacy-tooltip-microphone-names = Microphone in use: { $names }
privacy-tooltip-camera = Camera in use
privacy-tooltip-camera-names = Camera in use: { $names }
privacy-tooltip-screen = Screen is being captured
privacy-tooltip-screen-names = Being captured: { $names }
# Shown on a second line, below what is captured.
privacy-tooltip-screen-shared-with = Shared with: { $names }

## System info bar widget tooltips

# $usage is already formatted, e.g. "45%  62°C" or "12.3 / 32 GB (38%)".
sysinfo-tooltip-cpu = CPU: { $usage }
sysinfo-tooltip-memory = Memory: { $usage }
sysinfo-tooltip-disk = Disk: { $usage }
sysinfo-tooltip-gpu = GPU: { $usage }
# $download and $upload are speeds, e.g. "12.4 MB/s".
sysinfo-tooltip-network = Network: ↓ { $download }  ↑ { $upload }

## User menu widget

# Time since boot, e.g. "Up 2d 3h 20m".
user-uptime-days = Up { $days }d { $hours }h { $minutes }m
user-uptime-hours = Up { $hours }h { $minutes }m
user-uptime-minutes = Up { $minutes }m

## Theme picker menu widget

theme-picker-color-scheme = Color Scheme
theme-picker-scheme = Scheme
theme-picker-preference = Preference
theme-picker-mode = Mode
theme-picker-contrast = Contrast
theme-picker-light = Light
theme-picker-dark = Dark

## Wallpaper menu

wallpaper-menu-title = Wallpaper
wallpaper-menu-change-wallpaper-directory = Change wallpaper directory
wallpaper-menu-fit = Fit
wallpaper-menu-tint-wallpaper = Tint wallpaper
wallpaper-menu-strength = Strength
wallpaper-menu-cycle = Cycle wallpapers
wallpaper-menu-tint-unavailable = Only available with a static theme

## Weather menu widget

weather-current-conditions = Current Conditions
weather-sunrise = Sunrise
weather-sunset = Sunset
weather-daily-conditions = Daily Conditions
weather-hourly-conditions = Hourly Conditions
weather-loading = Weather loading…
weather-error = Error loading weather
weather-tab-current = Current
weather-tab-hourly = Hourly
weather-tab-daily = Daily
weather-error-network = Error loading weather. Check network.
weather-error-api-key-missing = Error loading weather. Api key missing.
weather-error-location-not-found = Error loading weather. Location not found.
weather-error-rate-limited = Error loading weather. Too many requests.
weather-error-other = Error loading weather.
# Follows the humidity number, which is shown in bold, e.g. "64% humidity".
weather-humidity-suffix = % humidity
# Follows the UV index number, which is shown in bold, e.g. "3 UV index".
# The leading {" "} keeps the space before the text.
weather-uv-index-suffix = {" "}UV index
weather-feels-like = Feels like: { $temperature }
weather-hourly-uv = { $uv } UV
# Caption of the UV index axis on the hourly graph.
weather-uv-axis = UV

## Clock tools menu widget (clock, alarm, timer, stopwatch and pomodoro)

clock-tools-clock = Clock
clock-tools-alarm = Alarm
clock-tools-timer = Timer
clock-tools-stopwatch = Stopwatch
clock-tools-pomodoro = Pomodoro
clock-tools-start = Start
clock-tools-pause = Pause
clock-tools-resume = Resume
clock-tools-lap = Lap
clock-tools-lap-number = Lap { $number }
clock-tools-hours = Hours
clock-tools-minutes = Minutes
clock-tools-seconds = Seconds
# Button that starts a timer of this length, e.g. "5m".
clock-tools-preset-minutes = { $minutes }m

world-clock-same-time = Same time
# How far a world clock is ahead of or behind the local time, e.g. "+5h 30m".
world-clock-hours = { $sign }{ $hours }h
world-clock-hours-minutes = { $sign }{ $hours }h { $minutes }m
world-clock-tomorrow = Tomorrow
world-clock-yesterday = Yesterday
# When it is another day there, e.g. "Tomorrow, +15h".
world-clock-day-difference = { $day }, { $difference }
world-clock-unknown = Unknown timezone
# Settings of the widget.
world-clocks-section = World clocks
world-clock-add = Add city
world-clock-name = Name
world-clock-no-timezones = No timezone data was found on this system.

# Notification shown when the timer runs out.
timer-finished = Timer finished
timer-finished-missed = It ran out while the computer was asleep or OkShell was closed.
# On the timer page and its notification, once the timer has run out.
timer-times-up = Time's up
timer-restart = Restart

alarm-add = Add alarm
alarm-none = No alarms
alarm-save = Save
alarm-once = Once
alarm-every-day = Every day
alarm-weekdays = Weekdays
alarm-snoozed-until = Snoozed until { $time }
alarm-dismiss = Dismiss
alarm-snooze = Snooze { $minutes }m
# Notifications. The body of the first is the time of the alarm.
alarm-ringing = Alarm
alarm-missed = Missed alarm
alarm-missed-body = The alarm at { $time } was missed.

pomodoro-focus = Focus
pomodoro-short-break = Short break
pomodoro-long-break = Long break
pomodoro-round = Round { $round } of { $rounds }
pomodoro-skip = Skip
# Notifications shown when a phase ends.
pomodoro-break-started = Time for a break
pomodoro-break-started-body = { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
}
pomodoro-break-over = Break is over
pomodoro-break-over-body = Start the next round when you are ready.
# Settings of the widget.
pomodoro-section = Pomodoro
pomodoro-in-minutes = In minutes.
pomodoro-rounds = Rounds
pomodoro-rounds-description = Focus rounds before a long break.

## Names of config values (okshell-config), used in settings and menus

# Bar widget names
bar-widget-audio-input = Audio Input
bar-widget-audio-output = Audio Output
bar-widget-audio-visualizer = Audio Visualizer
bar-widget-bar-toggle = Bar Toggle
bar-widget-battery = Battery
bar-widget-bluetooth = Bluetooth
bar-widget-clipboard = Clipboard
bar-widget-clock = Clock
bar-widget-cpu-usage = CPU Usage
bar-widget-disk-usage = Disk Usage
bar-widget-dock = Dock
bar-widget-gpu-usage = GPU Usage
bar-widget-hibernate = Hibernate
bar-widget-hypr-picker = Color Picker
bar-widget-idle-inhibitor = Idle Inhibitor
bar-widget-layout-switcher = Layout Switcher
bar-widget-lock = Lock
bar-widget-logout = Logout
bar-widget-media-controls = Media Controls
bar-widget-media-info = Media Info
bar-widget-memory-usage = Memory Usage
bar-widget-network = Network
bar-widget-network-usage = Network Usage
bar-widget-night-light = Night Light
bar-widget-notifications = Notifications
bar-widget-power-profile = Power Profile
bar-widget-privacy = Privacy
bar-widget-quick-settings = Quick Settings
bar-widget-reboot = Reboot
bar-widget-recording-indicator = Recording Indicator
bar-widget-removable-disks = Removable Disks
bar-widget-screenshot = Screenshot
bar-widget-shutdown = Shutdown
bar-widget-spacer = Spacer
bar-widget-suspend = Suspend
bar-widget-tray = Tray
bar-widget-vpn-indicator = VPN Indicator
bar-widget-wallpaper = Wallpaper
bar-widget-workspaces = Workspaces

# Menu widget names
menu-widget-app-launcher = App Launcher
menu-widget-audio-input = Audio Input
menu-widget-audio-output = Audio Output
menu-widget-battery = Battery
menu-widget-bluetooth = Bluetooth
menu-widget-brightness = Brightness
menu-widget-calendar = Calendar
menu-widget-clipboard = Clipboard
menu-widget-clock = Clock
menu-widget-clock-tools = Clock Tools
menu-widget-container = Container
menu-widget-cpu-usage = CPU Usage
menu-widget-date = Date
menu-widget-disk-usage = Disk Usage
menu-widget-divider = Divider
menu-widget-gpu-usage = GPU Usage
menu-widget-media-player = Media Player
menu-widget-memory-usage = Memory Usage
menu-widget-network = Network
menu-widget-network-usage = Network Usage
menu-widget-notifications = Notifications
menu-widget-power-profiles = Power Profiles
menu-widget-processes = Processes
menu-widget-quick-actions = Quick Actions
menu-widget-screenshots = Screenshots
menu-widget-screen-recording = Screen Recording
menu-widget-spacer = Spacer
menu-widget-theme-picker = Theme Picker
menu-widget-user = User
menu-widget-wallpaper = Wallpaper
menu-widget-weather = Weather
menu-widget-weather-daily-graph = Weather Daily Graph
menu-widget-weather-hourly-graph = Weather Hourly Graph

# Quick action names
quick-action-airplane-mode = Airplane Mode
quick-action-do-not-disturb = Do Not Disturb
quick-action-hibernate = Hibernate
quick-action-hypr-picker = Color Picker
quick-action-idle-inhibitor = Idle Inhibitor
quick-action-lock = Lock
quick-action-logout = Logout
quick-action-nightlight = Night Light
quick-action-reboot = Reboot
quick-action-settings = Settings
quick-action-shutdown = Shutdown
quick-action-suspend = Suspend

# Cava styles
cava-style-bars = Bars
cava-style-waveform = Waveform

# Weather location sources
location-source-coordinates = Coordinates
location-source-city = City

# Notification positions
notification-position-top-left = Top Left
notification-position-top-center = Top Center
notification-position-top-right = Top Right
notification-position-bottom-left = Bottom Left
notification-position-bottom-center = Bottom Center
notification-position-bottom-right = Bottom Right

# Temperature units
temperature-unit-metric = Metric
temperature-unit-imperial = Imperial

# Bar toggle actions
bar-toggle-option-toggle-all = Toggle all bars
bar-toggle-option-reveal-all = Reveal all bars
bar-toggle-option-hide-all = Hide all bars
bar-toggle-option-top = Toggle top bar
bar-toggle-option-bottom = Toggle bottom bar
bar-toggle-option-left = Toggle left bar
bar-toggle-option-right = Toggle right bar

# Bar widget click actions
click-action-nothing = Do nothing
click-action-open-menu = Open menu
click-action-toggle-mute = Toggle mute
click-action-toggle-networking = Toggle networking
click-action-toggle-airplane-mode = Toggle airplane mode
click-action-toggle-bluetooth = Toggle Bluetooth
click-action-play-pause = Play or pause
click-action-previous = Previous track
click-action-next = Next track
click-action-toggle-do-not-disturb = Toggle do not disturb
click-action-clear-all = Clear all notifications
click-action-run-command = Run command

# Media control buttons
media-control-shuffle = Shuffle
media-control-previous = Previous
media-control-play-pause = Play/Pause
media-control-next = Next
media-control-repeat = Repeat

# Media controls bar widget settings
bar-media-controls-section = Buttons
bar-media-controls-add-button = Add button

# Media info bar widget settings
bar-media-info-show-artist = Show artist
bar-media-info-min-length = Minimum length
bar-media-info-min-length-description = In pixels, along the bar. Shorter text is centered.
bar-media-info-max-length = Maximum length
bar-media-info-max-length-description = In pixels, along the bar. Longer text scrolls. Never less than the minimum.
bar-media-info-vertical-text-direction = Vertical text direction
bar-media-info-vertical-text-direction-description = How the text reads on left and right bars.
vertical-text-direction-top-to-bottom = Top to bottom
vertical-text-direction-bottom-to-top = Bottom to top

# Menu positions
position-left = Left
position-right = Right
position-top = Top
position-top-left = Top Left
position-top-right = Top Right
position-bottom = Bottom
position-bottom-left = Bottom Left
position-bottom-right = Bottom Right

# Wallpaper content fit
content-fit-contain = Contain
content-fit-cover = Cover
content-fit-fill = Fill
content-fit-scale-down = Scale Down

# Wallpaper cycling
cycle-order-in-order = In Order
cycle-order-random = Random
cycle-unit-seconds = Seconds
cycle-unit-minutes = Minutes
cycle-unit-hours = Hours
cycle-unit-days = Days

# Menu expansion
menu-expansion-always-expanded = Always Expanded
menu-expansion-expand-both-ways = Expand Both Ways
menu-expansion-expand-up = Expand Up
menu-expansion-expand-down = Expand Down

# Menu animation
animation-style-slide = Slide
animation-style-slide-fade = Slide + Fade
animation-style-wipe = Wipe
animation-style-fade = Fade
animation-style-zoom = Zoom
animation-ease-in = Ease In
animation-ease-out = Ease Out
animation-ease-in-out = Ease In & Out
animation-ease-type-linear = Linear
animation-ease-type-quad = Quad
animation-ease-type-cubic = Cubic
animation-ease-type-quint = Quint
animation-ease-type-expo = Expo
animation-ease-type-back = Back
animation-ease-type-elastic = Elastic
animation-ease-type-bounce = Bounce
animation-ease-type-spring = Spring

# Wallpaper color generation (matugen)
matugen-preference-darkness = Darkness
matugen-preference-lightness = Lightness
matugen-preference-saturation = Saturation
matugen-preference-less-saturation = Less Saturation
matugen-preference-value = Value
matugen-type-content = Content
matugen-type-expressive = Expressive
matugen-type-fidelity = Fidelity
matugen-type-fruit-salad = Fruit Salad
matugen-type-monochrome = Monochrome
matugen-type-neutral = Neutral
matugen-type-rainbow = Rainbow
matugen-type-tonal-spot = Tonal Spot
matugen-type-vibrant = Vibrant
matugen-mode-light = Light
matugen-mode-dark = Dark

# Theme names
theme-name-default = Default
theme-name-wallpaper = Wallpaper

## Other shell components

# Notification sent after a screenshot or recording is saved.
file-saved-notification-body = Saved to { $path }
file-saved-notification-view = View
file-saved-notification-show-in-files = Show in Files
color-picker-app-name = Color Picker
color-picker-copied = Copied color { $color } to clipboard
bluetooth-title = Bluetooth
bluetooth-hardware-missing = Bluetooth Hardware Missing
network-connecting = Connecting…
network-wifi-connected = Wifi Connected
network-wired = Wired
# A network name with an active WireGuard tunnel.
network-with-wireguard = { $network } (+WG)
power-profile-balanced = Balanced
power-profile-performance = Performance
power-profile-power-saver = Power Saver
power-profile-unknown = Unknown
lockscreen-scan-fingerprint = Scan fingerprint
lockscreen-use-password = Use password instead
lockscreen-authentication-failed = Authentication Failed
lockscreen-caps-lock-on = Caps Lock is on
battery-low = Battery low
battery-critical = Battery critically low
# $percent is the charge left.
battery-remaining = { $percent }% remaining
# Notification for when the computer slows itself down. The other two say why.
performance-reduced = Performance reduced
performance-reduced-heat = The computer is close to overheating.
performance-reduced-lap = The computer seems to be on your lap.
polkit-authentication-failed = Authentication failed. Try again.
wallpaper-grid-empty = No wallpapers available
# Button for a notification's default action.
notification-action-open = Open
# Shown on a popup that stands in for several notifications from the same app.
notification-more = +{ $count } more
