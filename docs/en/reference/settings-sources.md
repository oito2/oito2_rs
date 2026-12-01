🌐 [Português](../../pt-br/reference/settings-sources.md) | **English** | 🏠 [Index](../index.md)

---

# Settings Sources

## Summary

Where each `SystemSettings` value comes from on each system; the sections below list every key, file and API.

| Setting | Linux | Windows | macOS |
|---|---|---|---|
| `desktop_environment` | `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION` | — | — |
| `window_button_layout` | GSettings, `kwinrc`, `xfwm4.xml`, COSMIC files | Platform default | Platform default |
| `accent_color` | Portal, `kdeglobals` (KDE), GSettings (GNOME) | `UISettings` | `NSColor` |
| `color_scheme` | Portal, GSettings, `kdeglobals`, COSMIC file | `UISettings` | `AppleInterfaceStyle` |
| `high_contrast` | Portal, GSettings, `kdeglobals` | `AccessibilitySettings` | `NSWorkspace` |
| `reduce_motion` | Portal, GSettings, `kdeglobals` | `UISettings` | `NSWorkspace` |
| `text_scale_factor` | GSettings, `kcmfonts`, `xsettings.xml` | `UISettings` | `None` |
| `cursor_size` | GSettings, `kcminputrc`, `xsettings.xml`, COSMIC and LXQt files | `None` | `None` |

## Linux — Session

| Variable | `RawSettings` field |
|---|---|
| `XDG_CURRENT_DESKTOP` | `xdg_current_desktop` |
| `DESKTOP_SESSION` | `desktop_session` |
| `XDG_SESSION_TYPE` | `xdg_session_type` |

## Linux — GSettings

Stored in `gsettings` by `schema/key`, when the schema is installed: strings as `Text`, booleans as `Flag`, `i`/`u` integers as `Int` and doubles as `Double`.

| Schema | Key | Used for |
|---|---|---|
| `org.gnome.desktop.wm.preferences` | `button-layout` | Button layout of GNOME, Budgie, Pantheon, Unity, LXQt, unknown |
| `org.cinnamon.desktop.wm.preferences` | `button-layout` | Button layout of Cinnamon |
| `org.mate.Marco.general` | `button-layout` | Button layout of MATE |
| `org.gnome.desktop.interface` | `accent-color` | Named accent |
| `org.gnome.desktop.interface` | `gtk-theme` | High contrast ("highcontrast" in the name) |
| `org.gnome.desktop.interface` | `color-scheme` | Color scheme fallback |
| `org.gnome.desktop.a11y.interface` | `high-contrast` | High contrast |
| `org.gnome.desktop.interface` | `enable-animations` | Reduced motion (GNOME family) |
| `org.gnome.desktop.interface` | `text-scaling-factor` | Text scale factor (GNOME family) |
| `org.gnome.desktop.interface` | `cursor-size` | Cursor size (GNOME family) |
| `org.gnome.desktop.a11y.interface` | `reduced-motion` | Reduced motion (GNOME 50+) |
| `org.cinnamon.desktop.interface` | `enable-animations`, `text-scaling-factor`, `cursor-size` | Reduced motion, text scale factor and cursor size of Cinnamon |
| `org.cinnamon` | `desktop-effects-workspace` | Reduced motion of Cinnamon |
| `org.mate.interface` | `enable-animations`, `gtk-enable-animations` | Reduced motion of MATE |
| `org.mate.font-rendering` | `dpi` | Text scale factor of MATE |
| `org.mate.peripherals-mouse` | `cursor-size` | Cursor size of MATE |

## Linux — Configuration Files

Relative to `XDG_CONFIG_HOME` (or `$HOME/.config`); files larger than 1 MiB are ignored.

| File | Entry | `ConfigValues` field |
|---|---|---|
| `kwinrc` | `[org.kde.kdecoration2] ButtonsOnLeft` | `kwin_buttons_on_left` |
| `kwinrc` | `[org.kde.kdecoration2] ButtonsOnRight` | `kwin_buttons_on_right` |
| `kdeglobals` | `[General] AccentColor` (`r,g,b`) | `kde_accent_color` (`#RRGGBB`) |
| `kdeglobals` | `[General] ColorScheme` | `kde_color_scheme` |
| `kdeglobals` | `[KDE] LookAndFeelPackage` | `kde_look_and_feel_package` |
| `xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml` | property `button_layout` | `xfwm_button_layout` |
| `cosmic/com.system76.CosmicTk/v1/show_minimize` | `true`/`false` | `cosmic_show_minimize` |
| `cosmic/com.system76.CosmicTk/v1/show_maximize` | `true`/`false` | `cosmic_show_maximize` |
| `cosmic/com.system76.CosmicTheme.Mode/v1/is_dark` | `true`/`false` | `cosmic_is_dark` |
| `kdeglobals` | `[KDE] AnimationDurationFactor` | `kde_animation_duration_factor` (as written) |
| `kcmfonts` | `[General] forceFontDPI` | `kde_force_font_dpi` (as written) |
| `kcminputrc` | `[Mouse] cursorSize` | `kde_cursor_size` (as written) |
| `xfce4/xfconf/xfce-perchannel-xml/xsettings.xml` | property `DPI` (`Xft/DPI`) | `xfce_dpi` (as written) |
| `xfce4/xfconf/xfce-perchannel-xml/xsettings.xml` | property `CursorThemeSize` (`Gtk/CursorThemeSize`) | `xfce_cursor_size` (as written) |
| `cosmic/com.system76.CosmicComp/v1/cursor_size` | `Some(n)`, `n` or `None` | `cosmic_cursor_size` |
| `lxqt/session.conf` | `[Mouse] cursor_size` | `lxqt_cursor_size` (as written) |

## Linux — Settings Portal

`org.freedesktop.portal.Desktop`, `/org/freedesktop/portal/desktop`, interface `org.freedesktop.portal.Settings`, namespace `org.freedesktop.appearance`.

| Key | Type | `RawSettings` field |
|---|---|---|
| `accent-color` | `(ddd)`, components 0–1 (out of range when unset) | `system_accent` |
| `contrast` | `u`: 1 high, 0 normal | `system_high_contrast` |
| `color-scheme` | `u`: 1 dark, 2 light, 0 no preference | `color_scheme` |
| `reduced-motion` | `u`: 1 reduced, any other value no preference (GNOME 50+, Plasma 6.6+) | `system_reduce_motion` |

## Windows

| API | `RawSettings` field |
|---|---|
| `UISettings.GetColorValue(UIColorType::Accent)` | `system_accent` |
| `UISettings.GetColorValue(UIColorType::Background)` | `color_scheme` |
| `AccessibilitySettings.HighContrast` | `system_high_contrast` |
| `UISettings.AnimationsEnabled` (negated) | `system_reduce_motion` |
| `UISettings.TextScaleFactor` | `system_text_scale_factor` |

## macOS

| API | `RawSettings` field |
|---|---|
| `NSColor.controlAccentColor` (sRGB) | `system_accent` |
| `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` | `system_high_contrast` |
| `NSWorkspace.accessibilityDisplayShouldReduceMotion` | `system_reduce_motion` |
| `NSUserDefaults` `AppleInterfaceStyle` | `color_scheme` |
