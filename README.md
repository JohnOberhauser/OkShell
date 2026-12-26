# OkShell

<p align="center">
  <a href="https://johnoberhauser.github.io/OkShell/">
    <img src="docs/public/assets/logo.svg" alt="logo" width="300">
  </a>
</p>

<p align="center">
  <a href="https://johnoberhauser.github.io/OkShell/installation.html">
    <img
      src="https://img.shields.io/badge/Install%20OkShell-1E2326?style=for-the-badge&color=%23A7C080&link=https%3A%2F%2Fjohnoberhauser.github.io%2FOkShell%2F"
      alt="Install OkShell"
      style="height: 48px"
    />
  </a>
</p>

---

<p align="start">
    <a href="https://github.com/JohnOberhauser/OkShell/stargazers">
        <img
        src="https://img.shields.io/github/stars/JohnOberhauser/OkShell?style=for-the-badge&logo=github&logoColor=%231E2326&labelColor=%237A8478&color=%237A8478&link=https%3A%2F%2Fgithub.com%2FJohnOberhauser%2FOkShell%2Fstargazers"
        alt="Stars"
        style="height: 24px"
        />
    </a>
    <a href="https://discord.gg/8rZpwVkgjU">
        <img
        src="https://img.shields.io/badge/Discord-%237A8478?style=for-the-badge&logo=discord&logoColor=%231E2326&link=https%3A%2F%2Fdiscord.gg%2F8rZpwVkgjU"
        alt="Discord"
        style="height: 24px"
        />
    </a>
</p>

OkShell is a customizable desktop shell for Wayland. It is built in Rust using [Relm4](https://relm4.org/) and [wayle-services](https://github.com/wayle-rs/wayle-services).

Works on **Hyprland**, **niri**, **Sway** (1.9+) and **Umbriel**. See [Compositors](https://johnoberhauser.github.io/OkShell/compositors.html) for the differences.

![screenshot](/docs/public/assets/screenshot1.png)
![screenshot](/docs/public/assets/screenshot2.png)

<p align="center">
  <img src="docs/public/assets/screenshot3.png" width="49%">
  <img src="docs/public/assets/screenshot4.png" width="49%">
</p>
<p align="center">
  <img src="docs/public/assets/screenshot5.png" width="49%">
  <img src="docs/public/assets/screenshot6.png" width="49%">
</p>

### Features

- Customizable bars and menus
- Built-in static themes, plus wallpaper-based themes and theming of other programs with Matugen (optional)
- Wallpaper management
- Screenshot / screen recording tool
- Lock screen
- Idle management
- Polkit agent
- Clipboard manager
- Notifications
- Built-in settings UI

And more!

### Project history and AI notice

I started using a tiling Wayland compositor in 2022 and wrote [my own bar](https://github.com/JohnOberhauser/dotfiles/tree/main/legacy/eww) for it using [ElKowars wacky widgets](https://github.com/elkowar/eww). Eventually I switched to [AGS](https://aylur.github.io/ags/) and ended up doing multiple rewrites as AGS evolved ([v1](https://github.com/JohnOberhauser/dotfiles/tree/main/legacy/agsv1), [later version](https://github.com/JohnOberhauser/dotfiles/tree/main/legacy/ags)). At some point it outgrew my dotfiles, so I pulled it out into its own project, [OkPanel](https://github.com/JohnOberhauser/OkPanel).

I wanted to rewrite OkPanel in Rust, but didn't know where to start. Then in late 2025 I discovered [Wayle](https://github.com/wayle-rs/wayle), which showed me how to structure a project like this. Its [wayle-services](https://github.com/wayle-rs/wayle-services) library also handles the interaction with system services. In early 2026 I started the rewrite using Relm4 and wayle-services, and called it OkShell. I've since forked wayle-services directly into [this repo](crates/wayle) so I can make changes faster when I need them.

Early on I used AI lightly to help with some things, but the majority of the code was written by hand. In late 2026 I started using a coding agent to get features out faster. I review and test everything before it goes in. OkShell is still very much my own project, and I plan to keep working on it and supporting it.

### License

OkShell is licensed under the [GNU General Public License v3.0](LICENSE).
