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

OkShell manages notifications for you.  Notifications show the app's icon and any picture that came with them, tinted to match static color schemes.  You can turn the tint off in the notification settings.
It also warns you when your battery drops to 20%, 10% and 5%, and when a laptop on the performance profile slows down because it's too hot or on your lap.

### Battery Charge Limit

On laptops that support it, the battery menu has a switch that stops charging early, usually at 80%, to make the battery last longer.  Needs UPower to support your laptop.

### App Volume

The audio output menu has a volume slider and mute button for each app that's playing.  Settings -> Sound also lets you pick each app's output device.

### OSD

On screen display for volume and brightness.

### Wallpaper Management

OkShell manages wallpaper for you.
If your theme is set to Matugen, then your theme will change when you change your wallpaper.

OkShell can also cycle through the wallpapers in your wallpaper folder, in order or at random.
Set the time between wallpapers in the wallpaper settings, and turn cycling on or off there or in the wallpaper menu.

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
