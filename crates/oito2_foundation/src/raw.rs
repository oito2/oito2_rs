// Copyright (C) 2026  OITO2
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! What a platform reader collects before the settings are composed.

use std::collections::BTreeMap;

use crate::ColorScheme;

/// A GSettings value: a string, a boolean, an integer or a double.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[non_exhaustive]
pub enum SettingValue {
    /// A string value.
    Text(String),
    /// A boolean value.
    Flag(bool),
    /// An integer value (`i` or `u` keys).
    Int(i64),
    /// A double value (`d` keys).
    Double(f64),
}

/// The values the desktop configuration files hold, already extracted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default, rename_all = "camelCase"))]
#[non_exhaustive]
pub struct ConfigValues {
    /// `ButtonsOnLeft` of `[org.kde.kdecoration2]` in `kwinrc`.
    pub kwin_buttons_on_left: Option<String>,
    /// `ButtonsOnRight` of `[org.kde.kdecoration2]` in `kwinrc`.
    pub kwin_buttons_on_right: Option<String>,
    /// `AccentColor` of `[General]` in `kdeglobals`, as `#RRGGBB`.
    pub kde_accent_color: Option<String>,
    /// `ColorScheme` of `[General]` in `kdeglobals`.
    pub kde_color_scheme: Option<String>,
    /// `LookAndFeelPackage` of `[KDE]` in `kdeglobals`.
    pub kde_look_and_feel_package: Option<String>,
    /// The `button_layout` property of `xfwm4.xml`.
    pub xfwm_button_layout: Option<String>,
    /// COSMIC's `show_minimize` flag.
    pub cosmic_show_minimize: Option<bool>,
    /// COSMIC's `show_maximize` flag.
    pub cosmic_show_maximize: Option<bool>,
    /// COSMIC's `is_dark` theme mode flag.
    pub cosmic_is_dark: Option<bool>,
    /// `AnimationDurationFactor` of `[KDE]` in `kdeglobals`, as written.
    pub kde_animation_duration_factor: Option<String>,
    /// `forceFontDPI` of `[General]` in `kcmfonts`, as written.
    pub kde_force_font_dpi: Option<String>,
    /// `cursorSize` of `[Mouse]` in `kcminputrc`, as written.
    pub kde_cursor_size: Option<String>,
    /// The `DPI` property of Xfce's `xsettings.xml` (`Xft/DPI`), as written.
    pub xfce_dpi: Option<String>,
    /// The `CursorThemeSize` property of Xfce's `xsettings.xml`
    /// (`Gtk/CursorThemeSize`), as written.
    pub xfce_cursor_size: Option<String>,
    /// COSMIC's `cursor_size`: the number of `Some(n)` or a bare `n`;
    /// `None` for `None` or any other content.
    pub cosmic_cursor_size: Option<i64>,
    /// `cursor_size` of `[Mouse]` in LXQt's `session.conf`, as written.
    pub lxqt_cursor_size: Option<String>,
}

/// Everything a platform reader collects: the session variables, the
/// GSettings keys, the configuration values and the system's accent,
/// contrast, color scheme, motion and text scale. [`SystemSettings::compose`] turns it into a
/// [`SystemSettings`].
///
/// [`SystemSettings`]: crate::SystemSettings
/// [`SystemSettings::compose`]: crate::SystemSettings::compose
#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default, rename_all = "camelCase"))]
#[non_exhaustive]
pub struct RawSettings {
    /// `XDG_CURRENT_DESKTOP`.
    pub xdg_current_desktop: Option<String>,
    /// `DESKTOP_SESSION`.
    pub desktop_session: Option<String>,
    /// `XDG_SESSION_TYPE`, such as `wayland` or `x11`.
    pub xdg_session_type: Option<String>,
    /// GSettings values by `schema/key`, for the keys whose schema is
    /// installed.
    pub gsettings: BTreeMap<String, SettingValue>,
    /// Values from the KDE, Xfce, COSMIC and LXQt configuration files.
    pub config: ConfigValues,
    /// The accent color of the system as `#RRGGBB`: the settings portal's
    /// `accent-color` on Linux, where it wins over the desktop stores, and
    /// the system accent on Windows and macOS.
    pub system_accent: Option<String>,
    /// Whether the system asks for high contrast.
    pub system_high_contrast: bool,
    /// The scheme the system asks for: the settings portal on Linux, the
    /// system appearance elsewhere; `None` when it states no preference.
    pub color_scheme: Option<ColorScheme>,
    /// Whether the system asks for reduced motion: the settings portal's
    /// `reduced-motion` on Linux, the system preference elsewhere; `None`
    /// when it isn't reported.
    pub system_reduce_motion: Option<bool>,
    /// The text scale factor the system reports outside Linux, or `None`
    /// when it reports none.
    pub system_text_scale_factor: Option<f64>,
}

impl RawSettings {
    /// The string value of `key` in `schema`, if it was read and is a string.
    pub fn gsetting_text(&self, schema: &str, key: &str) -> Option<&str> {
        match self.gsettings.get(&format!("{schema}/{key}")) {
            Some(SettingValue::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// The boolean value of `key` in `schema`, if it was read and is a
    /// boolean.
    pub fn gsetting_flag(&self, schema: &str, key: &str) -> Option<bool> {
        match self.gsettings.get(&format!("{schema}/{key}")) {
            Some(SettingValue::Flag(flag)) => Some(*flag),
            _ => None,
        }
    }

    /// The integer value of `key` in `schema`, if it was read and is an
    /// integer.
    pub fn gsetting_int(&self, schema: &str, key: &str) -> Option<i64> {
        match self.gsettings.get(&format!("{schema}/{key}")) {
            Some(SettingValue::Int(value)) => Some(*value),
            _ => None,
        }
    }

    /// The double value of `key` in `schema`, if it was read and is a
    /// number. An integer counts too, since JSON doesn't keep `2.0` apart
    /// from `2`.
    pub fn gsetting_double(&self, schema: &str, key: &str) -> Option<f64> {
        match self.gsettings.get(&format!("{schema}/{key}")) {
            Some(SettingValue::Double(value)) => Some(*value),
            Some(SettingValue::Int(value)) => Some(*value as f64),
            _ => None,
        }
    }
}

/// The GSettings schemas the settings come from.
pub mod schemas {
    /// Window manager preferences of GNOME, Budgie, Pantheon and Unity.
    pub const GNOME_WM: &str = "org.gnome.desktop.wm.preferences";
    /// Window manager preferences of Cinnamon.
    pub const CINNAMON_WM: &str = "org.cinnamon.desktop.wm.preferences";
    /// Window manager preferences of MATE.
    pub const MATE_WM: &str = "org.mate.Marco.general";
    /// Interface preferences of GNOME: accent, GTK theme, color scheme,
    /// animations, text scale and cursor size.
    pub const GNOME_INTERFACE: &str = "org.gnome.desktop.interface";
    /// Accessibility preferences of GNOME: high contrast and reduced motion.
    pub const GNOME_A11Y: &str = "org.gnome.desktop.a11y.interface";
    /// Interface preferences of Cinnamon: animations, text scale and cursor
    /// size.
    pub const CINNAMON_INTERFACE: &str = "org.cinnamon.desktop.interface";
    /// Cinnamon's shell preferences, with the workspace effects.
    pub const CINNAMON: &str = "org.cinnamon";
    /// Interface preferences of MATE: animations.
    pub const MATE_INTERFACE: &str = "org.mate.interface";
    /// Font rendering preferences of MATE, with the font DPI.
    pub const MATE_FONTS: &str = "org.mate.font-rendering";
    /// Mouse preferences of MATE, with the cursor size.
    pub const MATE_MOUSE: &str = "org.mate.peripherals-mouse";
}

/// The GSettings keys a reader collects, by schema.
pub const GSETTINGS_KEYS: &[(&str, &str)] = &[
    (schemas::GNOME_WM, "button-layout"),
    (schemas::CINNAMON_WM, "button-layout"),
    (schemas::MATE_WM, "button-layout"),
    (schemas::GNOME_INTERFACE, "accent-color"),
    (schemas::GNOME_INTERFACE, "gtk-theme"),
    (schemas::GNOME_INTERFACE, "color-scheme"),
    (schemas::GNOME_A11Y, "high-contrast"),
    (schemas::GNOME_INTERFACE, "enable-animations"),
    (schemas::GNOME_INTERFACE, "text-scaling-factor"),
    (schemas::GNOME_INTERFACE, "cursor-size"),
    (schemas::GNOME_A11Y, "reduced-motion"),
    (schemas::CINNAMON_INTERFACE, "enable-animations"),
    (schemas::CINNAMON_INTERFACE, "text-scaling-factor"),
    (schemas::CINNAMON_INTERFACE, "cursor-size"),
    (schemas::CINNAMON, "desktop-effects-workspace"),
    (schemas::MATE_INTERFACE, "enable-animations"),
    (schemas::MATE_INTERFACE, "gtk-enable-animations"),
    (schemas::MATE_FONTS, "dpi"),
    (schemas::MATE_MOUSE, "cursor-size"),
];

/// The configuration files a reader collects, relative to `XDG_CONFIG_HOME`.
pub mod files {
    /// KWin's settings, with the decoration buttons.
    pub const KWINRC: &str = "kwinrc";
    /// KDE's global settings, with the accent, color scheme, look-and-feel
    /// and animation speed.
    pub const KDEGLOBALS: &str = "kdeglobals";
    /// KDE's font settings, with the forced font DPI.
    pub const KCMFONTS: &str = "kcmfonts";
    /// KDE's input settings, with the cursor size.
    pub const KCMINPUTRC: &str = "kcminputrc";
    /// Xfwm4's xfconf channel, with the button layout.
    pub const XFWM: &str = "xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml";
    /// Xfce's xsettings xfconf channel, with the font DPI and cursor size.
    pub const XSETTINGS: &str = "xfce4/xfconf/xfce-perchannel-xml/xsettings.xml";
    /// COSMIC's `show_minimize` flag.
    pub const COSMIC_MINIMIZE: &str = "cosmic/com.system76.CosmicTk/v1/show_minimize";
    /// COSMIC's `show_maximize` flag.
    pub const COSMIC_MAXIMIZE: &str = "cosmic/com.system76.CosmicTk/v1/show_maximize";
    /// COSMIC's `is_dark` theme mode flag.
    pub const COSMIC_DARK: &str = "cosmic/com.system76.CosmicTheme.Mode/v1/is_dark";
    /// COSMIC's cursor size.
    pub const COSMIC_CURSOR_SIZE: &str = "cosmic/com.system76.CosmicComp/v1/cursor_size";
    /// LXQt's session settings, with the cursor size.
    pub const LXQT_SESSION: &str = "lxqt/session.conf";
    /// Every file, in the order above.
    pub const ALL: &[&str] = &[
        KWINRC,
        KDEGLOBALS,
        KCMFONTS,
        KCMINPUTRC,
        XFWM,
        XSETTINGS,
        COSMIC_MINIMIZE,
        COSMIC_MAXIMIZE,
        COSMIC_DARK,
        COSMIC_CURSOR_SIZE,
        LXQT_SESSION,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_typed_gsettings_values() {
        let mut raw = RawSettings::default();
        raw.gsettings.insert(
            "org.gnome.desktop.interface/gtk-theme".into(),
            SettingValue::Text("Adwaita".into()),
        );
        raw.gsettings.insert(
            "org.gnome.desktop.a11y.interface/high-contrast".into(),
            SettingValue::Flag(true),
        );
        assert_eq!(
            raw.gsetting_text(schemas::GNOME_INTERFACE, "gtk-theme"),
            Some("Adwaita")
        );
        assert_eq!(
            raw.gsetting_flag(schemas::GNOME_INTERFACE, "gtk-theme"),
            None
        );
        assert_eq!(
            raw.gsetting_flag(schemas::GNOME_A11Y, "high-contrast"),
            Some(true)
        );
        assert_eq!(
            raw.gsetting_text(schemas::GNOME_A11Y, "high-contrast"),
            None
        );
    }

    #[test]
    fn reads_numeric_gsettings_values() {
        let mut raw = RawSettings::default();
        raw.gsettings.insert(
            "org.gnome.desktop.interface/cursor-size".into(),
            SettingValue::Int(24),
        );
        raw.gsettings.insert(
            "org.mate.font-rendering/dpi".into(),
            SettingValue::Double(120.0),
        );
        assert_eq!(
            raw.gsetting_int(schemas::GNOME_INTERFACE, "cursor-size"),
            Some(24)
        );
        assert_eq!(
            raw.gsetting_double(schemas::GNOME_INTERFACE, "cursor-size"),
            Some(24.0)
        );
        assert_eq!(raw.gsetting_int(schemas::MATE_FONTS, "dpi"), None);
        assert_eq!(raw.gsetting_double(schemas::MATE_FONTS, "dpi"), Some(120.0));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_for_the_webview() {
        let mut raw = RawSettings {
            xdg_current_desktop: Some("GNOME".into()),
            ..Default::default()
        };
        raw.gsettings.insert(
            "org.gnome.desktop.a11y.interface/high-contrast".into(),
            SettingValue::Flag(true),
        );
        raw.gsettings.insert(
            "org.gnome.desktop.interface/text-scaling-factor".into(),
            SettingValue::Double(1.25),
        );
        raw.gsettings.insert(
            "org.gnome.desktop.interface/cursor-size".into(),
            SettingValue::Int(48),
        );
        raw.config.cosmic_show_minimize = Some(false);
        raw.config.cosmic_cursor_size = Some(32);
        raw.color_scheme = Some(ColorScheme::Dark);
        raw.system_reduce_motion = Some(true);
        let json = serde_json::to_value(&raw).unwrap();
        assert_eq!(json["xdgCurrentDesktop"], "GNOME");
        assert_eq!(json["desktopSession"], serde_json::Value::Null);
        assert_eq!(
            json["gsettings"]["org.gnome.desktop.a11y.interface/high-contrast"],
            true
        );
        assert_eq!(
            json["gsettings"]["org.gnome.desktop.interface/text-scaling-factor"],
            1.25
        );
        assert_eq!(
            json["gsettings"]["org.gnome.desktop.interface/cursor-size"],
            48
        );
        assert_eq!(json["config"]["cosmicShowMinimize"], false);
        assert_eq!(json["config"]["cosmicCursorSize"], 32);
        assert_eq!(json["config"]["kdeForceFontDpi"], serde_json::Value::Null);
        assert_eq!(json["xdgSessionType"], serde_json::Value::Null);
        assert_eq!(json["systemReduceMotion"], true);
        assert_eq!(json["systemTextScaleFactor"], serde_json::Value::Null);
        assert_eq!(
            json["config"]["kdeLookAndFeelPackage"],
            serde_json::Value::Null
        );
        assert_eq!(json["systemAccent"], serde_json::Value::Null);
        assert_eq!(json["systemHighContrast"], false);
        assert_eq!(json["colorScheme"], "dark");
        let back: RawSettings = serde_json::from_value(json).unwrap();
        assert_eq!(back, raw);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn deserializes_the_payload_of_older_readers() {
        let json = r##"{
            "xdgCurrentDesktop": "KDE",
            "desktopSession": null,
            "gsettings": { "org.gnome.desktop.interface/accent-color": "teal" },
            "config": { "kwinButtonsOnLeft": "MS", "kwinButtonsOnRight": "HIAX",
                        "kdeAccentColor": null, "kdeColorScheme": null, "xfwmButtonLayout": null,
                        "cosmicShowMinimize": null, "cosmicShowMaximize": null },
            "systemAccent": "#3DAEE9",
            "systemHighContrast": false
        }"##;
        let raw: RawSettings = serde_json::from_str(json).unwrap();
        assert_eq!(raw.xdg_current_desktop.as_deref(), Some("KDE"));
        assert_eq!(raw.config.kwin_buttons_on_left.as_deref(), Some("MS"));
        assert_eq!(raw.config.kde_look_and_feel_package, None);
        assert_eq!(raw.config.cosmic_is_dark, None);
        assert_eq!(raw.color_scheme, None);
        assert_eq!(raw.system_reduce_motion, None);
        assert_eq!(raw.config.kde_cursor_size, None);
        assert_eq!(
            raw.gsettings["org.gnome.desktop.interface/accent-color"],
            SettingValue::Text("teal".into())
        );
    }
}
