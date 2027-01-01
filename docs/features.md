# Features

OkShell has many built-in features.

### The Frame

The frame is drawn around the outer edge of the screen and contains bars and menus.
The frame can be hidden if you would rather the bars not appear to be connected to each other.

### Bars

Bars can be configured with various widgets.
You can have a top, bottom, right and/or left bar.

::: details Available bar widgets
Audio Input  
Audio Output  
Audio Visualizer  
Bar Toggle  
Battery  
Bluetooth  
Clipboard  
Clock  
Cpu Usage  
Disk Usage  
Dock  
Gpu Usage  
Hibernate  
Color Picker  
Idle Inhibitor  
Layout Switcher  
Lock  
Logout  
Media Controls  
Media Info  
Memory Usage  
Network  
Network Usage  
Night Light  
Notifications  
Power Profile  
Privacy  
Quick Settings  
Reboot  
Recording Indicator  
Removable Disks  
Screenshot  
Shutdown  
Spacer  
Suspend  
Tray  
Vpn Indicator  
Wallpaper  
Workspaces  
:::

### Menus

There are various menus that can be opened through `okshellctl` or by click bar widgets.

::: details Available menus
App Launcher  
Audio Input  
Audio Output  
Battery  
Bluetooth  
Clock  
Clipboard  
Media  
Network  
Quick Settings  
Notifications  
Screen Share  
Screenshot  
System Info  
Wallpaper  
:::

Each menu's widgets can be customized, and the layouts can be changed.

::: details Available menu widgets
App Launcher  
Audio Input  
Audio Output  
Battery  
Bluetooth  
Brightness  
Calendar  
Clipboard  
Clock  
Clock Tools  
Container  
Cpu Usage  
Date  
Disk Usage  
Divider  
Gpu Usage  
Media Player  
Memory Usage  
Network  
Network Usage  
Notifications  
PowerProfiles  
Processes  
Quick Action: Airplane Mode  
Quick Action: Do Not Disturb  
Quick Action: Hibernate  
Quick Action: Color Picker  
Quick Action: Idle Inhibitor  
Quick Action: Lock  
Quick Action: Logout  
Quick Action: Nightlight  
Quick Action: Reboot  
Quick Action: Settings  
Quick Action: Shutdown  
Quick Action: Suspend  
Screenshots  
Screen Recording  
Spacer  
Theme Picker  
User  
Wallpaper  
Weather  
Weather Daily Graph  
Weather Hourly Graph  
:::

### Notifications

OkShell manages notifications for you.  Notifications show the app's icon and any picture that came with them, tinted to match static color schemes.  You can turn the tint off with the app icon filter in Settings -> Theme.
It also warns you when your battery drops to 20%, 10% and 5%, and when a laptop on the performance profile slows down because it's too hot or on your lap.

### Battery Charge Limit

On laptops that support it, the battery menu has a switch that stops charging early, usually at 80%, to make the battery last longer.  Needs UPower to support your laptop.

### App Volume

The audio output menu has a volume slider and mute button for each app that's playing.  Settings -> Sound also lets you pick each app's output device.

### OSD

On screen display for volume and brightness.

### Wallpaper Management

OkShell manages wallpaper for you.
If your color scheme is set to `Wallpaper`, your theme will change when you change your wallpaper. This needs [Matugen](/matugen).

Wallpapers can be animated: besides images, you can use GIFs and videos (`mp4`, `m4v`, `mkv`, `webm`, `mov` and `avi`).
They play in a loop without sound, and pause while no monitor shows them. The lockscreen and the `Wallpaper` color scheme use the first frame.
Videos are played from where they are, so keep the file in place. If it's gone, the first frame stays as the wallpaper.
With the theme filter on, OkShell first saves a tinted copy of the video, and shows the first frame until that's done. Copies are kept in `~/.cache/okshell/filtered_wallpapers`, up to 2 GB in total.

OkShell can also cycle through the wallpapers in your wallpaper folder, in order or at random.
Set the time between wallpapers in the wallpaper settings, and turn cycling on or off there or in the wallpaper menu.

### Screenshots and Screen Recording

Capture a region, a monitor or a window from the screenshot menu, with an optional delay.
Screenshots can be saved to a file, copied to the clipboard, or both.
Recordings can be MP4 or GIF, and MP4 recordings can include speaker and microphone audio.

Capturing a window isn't available on every compositor. See [Compositors](/compositors).

### Screen Sharing

When an app asks to share the screen, you can choose what to share in OkShell's own menu.
It has to be set up first. See [Screen sharing](/screensharing).

### Clipboard History

The clipboard menu keeps the last 100 things you copied, including images, until OkShell is closed.
If they take up more than 64 MB in total, the oldest ones are removed sooner.

### Removable Disks

The removable disks bar widget lets you mount and unmount disks, and open them in your file manager.
OkShell also notifies you when a disk is connected, mounted or unmounted.

OkShell can mount disks as soon as they're plugged in. This is off by default. Turn it on in Settings -> Removable disks, where you can also turn off the notifications.

### Night Light

Night light makes the screen's colors warmer.
Set the color temperature in Settings -> Night Light, where you can also have it turn on and off at set times.

### Clock Tools

The clock tools menu widget has world clocks, alarms, a timer, a stopwatch and a pomodoro timer.

### Privacy Indicator

The privacy bar widget shows when the microphone or camera is in use, or the screen is being captured, and which apps are doing it.
Programs that capture the screen without PipeWire, such as `wf-recorder`, aren't named.
On Sway and Umbriel, it can't show when the screen is being shared.

### Lock Screen

The lockscreen shares the same wallpaper as your desktop.
On Hyprland, I recommend setting session lock xray to true in your config for a smooth animation when locking and unlocking.

```
hl.config({
    misc = {
        session_lock_xray               = true,
    },
})
```

### Idle Management

OkShell can lock the session when you're away, and suspend once it has been locked for a while.
It also locks before sleep and on `loginctl lock-session`, and apps such as video players can keep the session from locking.

Idle management is off by default. Turn it on in Settings -> Idle.

### Polkit Agent

Okshell comes with a polkit agent.
