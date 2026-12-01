🌐 [Português](../../pt-br/architecture/readers.md) | **English** | 🏠 [Index](../index.md)

---

# Readers

`read_raw_settings()` dispatches to the reader of the running platform (`crates/oito2_settings/src/{linux,windows,macos}/`). Every reader returns a `RawSettings` and never fails.

## Linux

`linux::read` fills, in order:

1. **Session variables** — `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION`, `XDG_SESSION_TYPE`.
2. **GSettings** (`linux/gsettings.rs`) — each `(schema, key)` of `oito2_foundation::raw::GSETTINGS_KEYS` whose schema is installed and has the key. GIO aborts the process on an unknown schema or key, so `SettingsSchemaSource::lookup` and `has_key` run first. String, boolean, integer (`i`, `u`) and double values are kept, by `schema/key`.
3. **Configuration files** (`config.rs`) — under `XDG_CONFIG_HOME` when it is an absolute path, else `$HOME/.config`. Each file of `raw::files` is read when it exists, is a regular file and is at most 1 MiB, and parsed by `parsers.rs` (INI groups for `kwinrc`, `kdeglobals`, `kcmfonts`, `kcminputrc` and LXQt's `session.conf`, the xfconf XML properties of `xfwm4.xml` and `xsettings.xml`, `true`/`false` and `Some(n)` for COSMIC); each file is read once.
4. **Settings portal** (`linux/portal.rs`) — on a thread of its own while GSettings and the files are read, one `org.freedesktop.portal.Settings.ReadAll` call on the shared session bus connection for the `org.freedesktop.appearance` namespace (when several portal backends report it, the first one with a key wins): `accent-color` (`(ddd)`, components 0–1), `contrast` (`u`, 1 is high), `color-scheme` (`u`: 1 dark, 2 light, 0 no preference) and `reduced-motion` (`u`, 1 is reduced). The call times out after 1 s, and then every portal value counts as missing until the watcher reads again on the portal's `SettingChanged`; without a bus or a portal nothing changes.

## Windows

`windows::read` (`windows/mod.rs`):

- `UISettings.GetColorValue(Accent)` → `system_accent`.
- `UISettings.GetColorValue(Background)` → `color_scheme`: `Light` when `(5·G + 2·R + B) / 8 > 128`, else `Dark`.
- `AccessibilitySettings.HighContrast` → `system_high_contrast`.
- `UISettings.AnimationsEnabled` → `system_reduce_motion` (true when the animations are off).
- `UISettings.TextScaleFactor` ("Text size", 1.0 to 2.25) → `system_text_scale_factor`.

## macOS

`macos::read` (`macos/mod.rs`):

- `NSColor.controlAccentColor` converted to sRGB → `system_accent`.
- `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` → `system_high_contrast`.
- `NSWorkspace.accessibilityDisplayShouldReduceMotion` → `system_reduce_motion`. macOS has no system text scale, so `system_text_scale_factor` stays `None`.
- `NSUserDefaults.standardUserDefaults` `AppleInterfaceStyle` → `color_scheme`: `Dark` when it is `Dark`, else `Light`. The user default is read instead of `NSApp.effectiveAppearance`, which needs a running `NSApplication`.

## Other Platforms

`read_raw_settings` returns `RawSettings::default()`.
