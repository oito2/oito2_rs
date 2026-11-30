# Changelog

All notable changes to `oito2_foundation` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `SystemSettings` fields `reduce_motion` (`Option<bool>`), `text_scale_factor` (`Option<f64>`) and `cursor_size` (`Option<u32>`), serialized as `reduceMotion`, `textScaleFactor` and `cursorSize`. They are `None` in `fallback` and, until the readers provide them, in `compose`.

### Changed

- **Breaking:** `SystemSettings` no longer implements `Eq` (it holds an `f64`), and code that builds it with a struct literal must set the new fields.
- Parity fixture updated to `oito2_ui` `2f0271b`.

### Fixed

- Linux accent: the settings portal's accent (`raw.system_accent`) now wins over `kdeglobals` and the GNOME key, and the GNOME `accent-color` key is read on GNOME alone. Other desktops that install the GNOME schema (Cinnamon, MATE, Budgie, Xfce, COSMIC...) no longer report its default `#3584E4`; without a portal accent they have none.

## [0.1.1] - 2026-11-17

### Changed

- The README on crates.io shows the oito2_rs header, and the documentation on docs.rs its logo and favicon. No code changes; released with `oito2_settings` 0.1.1, which shares the workspace version.

## [0.1.0] - 2026-11-10

### Added

- `README.md` with usage and features, the GPL-3.0 `LICENSE` in the package, and docs.rs metadata (all features; Linux, Windows and macOS targets).
- `OperatingSystem`, `Density` and `Platform` with the ergonomics flags of `oito2_ui`.
- `DesktopEnvironment` with `detect` from `XDG_CURRENT_DESKTOP` and `DESKTOP_SESSION`.
- `WindowButton`, `WindowButtonLayout` (GNOME, KDE and Xfwm parsers, per-style defaults) and `WindowControlStyle::resolve`.
- `DecorationMode` with `platform_default`, `FromStr` and `ParseDecorationModeError`, moved from `tauri-plugin-oito2-window`.
- `window_menu::{supported, validate_position}`, moved from `tauri-plugin-oito2-window`.
- `AccentColor` with the nine GNOME palette names and their hex values.
- `ColorScheme` with the portal and GNOME preference mappings.
- `raw::{RawSettings, ConfigValues, SettingValue}`, moved from `tauri-plugin-oito2-settings`, with the new optional fields `colorScheme`, `config.kdeLookAndFeelPackage` and `config.cosmicIsDark`, the `schemas` and `files` constants and `GSETTINGS_KEYS` (now with `org.gnome.desktop.interface color-scheme`).
- `SystemSettings` with `fallback` and `compose`, the rules of `oito2_ui_settings` including the color scheme fallback per desktop.
- Parity test against `tests/fixtures/foundation.json` and the composition cases of `oito2_uikit` and `oito2_ui_settings`.

[Unreleased]: https://github.com/oito2/oito2_rs/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/oito2/oito2_rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/oito2/oito2_rs/releases/tag/v0.1.0
