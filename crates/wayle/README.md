# Vendored wayle services

Copied from [wayle-services](https://github.com/wayle-rs/wayle-services) at
`33041ffc5f538322c2edab9068e011ed0ed476b9`. MIT licensed, see `LICENSE`.
`wayle-cava/cava` is from [cava](https://github.com/karlstav/cava) at
`b8f6c8d2004a7ab914905650d09bf9b704f1e4b6`, reduced to its license, `src` and
`include`.

## Changes from upstream

- `wayle-sysinfo`: `name` and `is_removable` on `DiskData`
  ([#57](https://github.com/wayle-rs/wayle-services/pull/57)).
- `wayle-network`: WireGuard tunnel management, by Daniel Ostrow
  ([#8](https://github.com/wayle-rs/wayle-services/pull/8)), with changes:
  tunnels are updated in place instead of rebuilt, and follow saved profiles and
  connection state; the unfinished `.conf` import is removed;
  `WireGuard::activate` takes a tunnel.
- `wayle-network`: `wired` follows the ethernet device in use
  ([#47](https://github.com/wayle-rs/wayle-services/pull/47)).
- `wayle-media`: players are registered in the background, `playerctld` is
  ignored, and track IDs sent as object paths are read
  ([#45](https://github.com/wayle-rs/wayle-services/pull/45)).
- `wayle-notification`: a timeout of 0 never expires
  ([#53](https://github.com/wayle-rs/wayle-services/pull/53)), and an app can
  reuse the ID of a notification it closed
  ([#54](https://github.com/wayle-rs/wayle-services/pull/54)).
  Also, a timeout only applies to the notification it was set for, not to a later
  one with the same ID, and stored leftovers with a timeout of 0 are cleared once.
- `wayle-systray`: one task owns the tray items
  ([#34](https://github.com/wayle-rs/wayle-services/pull/34)), with changes: an
  item's owner is looked up instead of assumed to be whoever registered it; an
  item is removed when its app releases its name; the menu listener follows the
  menu path; properties are read again in one call; and there are tests that run
  against `dbus-daemon`.
- Manifests: package metadata and lints are written into each crate instead of
  inherited from wayle's workspace. Dependency versions come from OkShell's
  workspace.
- Ported to zbus 6, sysinfo 0.40 and rusqlite 0.44. `Error::InvalidObjectPath`
  (`wayle-battery`) and `Error::ZVariant` (`wayle-systray`) are gone, because
  zbus 6 has a single error type.
- `wayle-audio`: the PulseAudio main loop no longer holds an `AsyncFd` while
  running callbacks, which may close its fd.
- `wayle-cava`: bindgen's `runtime` feature is off, as it breaks `pam-sys`.
- `wayle-bluetooth`: the service starts without BlueZ, and when BlueZ stops or
  restarts, it loads the adapters and devices again and registers its pairing
  agent again.
- `wayle-sysinfo`: GPU metrics, based on
  [#12](https://github.com/wayle-rs/wayle-services/pull/12). That is for NVIDIA
  only; this also reads AMD GPUs, lets idle GPUs power down, reads off the async
  threads, and lists each GPU instead of averaging them.
- `wayle-weather`: `WeatherService::retry`; location lookups are retried like
  forecasts; requests time out; a replaced polling task no longer overwrites the
  status of its replacement.

Add any further changes to this list.
