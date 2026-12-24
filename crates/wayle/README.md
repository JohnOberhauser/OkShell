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
  ([#8](https://github.com/wayle-rs/wayle-services/pull/8)).
- Manifests: package metadata and lints are written into each crate instead of
  inherited from wayle's workspace. `zbus` and `libc` are pinned per crate
  because OkShell's workspace uses newer, incompatible versions.

Add any further changes to this list.
