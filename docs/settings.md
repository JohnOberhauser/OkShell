# Settings

![screenshot](/assets/settings.png)

### Changing settings

All configuration settings can be changed in the settings window.

You can open the settings window in the following ways:

- Open the `OkShell Settings` app from the app launcher.
- Use the CLI command `okshellctl settings`.
- Click the Quick Action Settings menu widget.

You can also edit the yaml config file directly in `~/.config/okshell/profiles/default.yaml`

::: info NOTE
The default.yaml file is created automatically after changing any setting. If you have not changed a setting yet, it will not exist.
:::

### Network

Settings -> Network shows the details of the current connection, and lets you manage saved networks and WireGuard connections.
These settings belong to NetworkManager, so they are not part of the yaml config or its profiles.

### Bluetooth

Settings -> Bluetooth lets you make this PC discoverable, rename it, and manage paired devices.
Pair new devices from the Bluetooth menu.

### Sound

Settings -> Sound has the output and input devices, their volume and balance, the volume and device of each app, and the modes of sound cards.

### Power

Settings -> Power has the power profile, the battery's health and charge limit, and tells you when the PC is being slowed down.
It only shows what your PC supports. The charge limit is also in the battery menu.

### User

Settings -> User lets you change your picture and full name.
These belong to AccountsService, so login screens that support it show them too.

### Profiles

If you want to experiment with different settings, you can create multiple profiles.
Open Settings -> General -> New Profile
This will create a new yaml file in `~/.config/okshell/profiles/`
