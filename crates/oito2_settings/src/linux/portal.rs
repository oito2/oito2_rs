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

//! The `org.freedesktop.appearance` keys of the XDG settings portal, read over
//! the session bus.

use gio::prelude::*;

use crate::{ColorScheme, RawSettings};

/// The bus name of the desktop portal.
pub const BUS_NAME: &str = "org.freedesktop.portal.Desktop";
/// The object path of the desktop portal.
pub const OBJECT_PATH: &str = "/org/freedesktop/portal/desktop";
/// The settings interface of the desktop portal.
pub const INTERFACE: &str = "org.freedesktop.portal.Settings";
/// The namespace of the appearance keys.
pub const APPEARANCE: &str = "org.freedesktop.appearance";
/// How long the portal may take to answer, in milliseconds. A portal that
/// doesn't answer in time counts as missing; the watcher reads again when it
/// reports a change.
const TIMEOUT: i32 = 1000;

/// The `org.freedesktop.appearance` values the desktop portal reports.
#[derive(Debug, Default, PartialEq)]
pub struct Appearance {
    /// `accent-color`, as `#RRGGBB`.
    pub accent: Option<String>,
    /// `contrast`: whether it is 1, high contrast.
    pub high_contrast: Option<bool>,
    /// `color-scheme`.
    pub color_scheme: Option<ColorScheme>,
    /// `reduced-motion`.
    pub reduce_motion: Option<bool>,
}

impl Appearance {
    /// Copies the reported values into `raw`, leaving the others as they are.
    pub fn apply(self, raw: &mut RawSettings) {
        if let Some(accent) = self.accent {
            raw.system_accent = Some(accent);
        }
        if let Some(high_contrast) = self.high_contrast {
            raw.system_high_contrast = high_contrast;
        }
        if let Some(color_scheme) = self.color_scheme {
            raw.color_scheme = Some(color_scheme);
        }
        if let Some(reduce_motion) = self.reduce_motion {
            raw.system_reduce_motion = Some(reduce_motion);
        }
    }
}

/// Reads every `org.freedesktop.appearance` key from the desktop portal in one
/// `ReadAll` call on the shared session bus connection. Without a session bus,
/// without a portal or when it doesn't answer within [`TIMEOUT`], nothing is
/// reported.
pub fn read() -> Appearance {
    let Ok(connection) = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>) else {
        return Appearance::default();
    };
    let reply = connection.call_sync(
        Some(BUS_NAME),
        OBJECT_PATH,
        INTERFACE,
        "ReadAll",
        Some(&(vec![APPEARANCE],).to_variant()),
        None,
        gio::DBusCallFlags::NONE,
        TIMEOUT,
        None::<&gio::Cancellable>,
    );
    reply
        .ok()
        .map(|reply| appearance_of(&reply))
        .unwrap_or_default()
}

/// Extracts the appearance values from a `ReadAll` reply, `(a{sa{sv}})`.
/// The reply may hold the namespace once per portal backend; for each key the
/// first backend that has it wins, as with `ReadOne`.
fn appearance_of(reply: &glib::Variant) -> Appearance {
    let Some(namespaces) = reply.try_child_value(0) else {
        return Appearance::default();
    };
    let dicts: Vec<glib::VariantDict> = (0..namespaces.n_children())
        .map(|index| namespaces.child_value(index))
        .filter(|entry| {
            entry
                .try_child_value(0)
                .is_some_and(|name| name.str() == Some(APPEARANCE))
        })
        .filter_map(|entry| entry.try_child_value(1))
        .map(|keys| glib::VariantDict::new(Some(&keys)))
        .collect();
    let value = |key: &str| {
        dicts
            .iter()
            .find_map(|dict| dict.lookup_value(key, None))
            .and_then(unboxed)
    };
    Appearance {
        accent: value("accent-color")
            .and_then(|accent| accent.get::<(f64, f64, f64)>())
            .and_then(|(red, green, blue)| crate::color::rgb_hex(red, green, blue)),
        high_contrast: value("contrast")
            .and_then(|contrast| contrast.get::<u32>())
            .map(|contrast| contrast == 1),
        color_scheme: value("color-scheme")
            .and_then(|scheme| scheme.get::<u32>())
            .and_then(ColorScheme::from_portal),
        reduce_motion: value("reduced-motion").and_then(|motion| reduced_motion(&motion)),
    }
}

/// Unwraps `value` from the variants it may be boxed in.
fn unboxed(mut value: glib::Variant) -> Option<glib::Variant> {
    // `as_variant` asserts on values that aren't boxed variants, so the type is
    // checked before each unboxing.
    while value.type_() == glib::VariantTy::VARIANT {
        value = value.as_variant()?;
    }
    Some(value)
}

/// Maps a portal `reduced-motion` value: 1 asks for reduced motion and any
/// other number states no preference; `None` when it isn't a `u32`.
fn reduced_motion(value: &glib::Variant) -> Option<bool> {
    value.get::<u32>().map(|motion| motion == 1)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// A `ReadAll` reply holding `keys` in the appearance namespace.
    fn reply(keys: &[(&str, glib::Variant)]) -> glib::Variant {
        let keys: HashMap<String, glib::Variant> = keys
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect();
        let mut namespaces = HashMap::new();
        namespaces.insert(APPEARANCE.to_owned(), keys);
        (namespaces,).to_variant()
    }

    #[test]
    fn maps_the_reduced_motion_value() {
        assert_eq!(reduced_motion(&1u32.to_variant()), Some(true));
        assert_eq!(reduced_motion(&0u32.to_variant()), Some(false));
        assert_eq!(reduced_motion(&2u32.to_variant()), Some(false));
        assert_eq!(reduced_motion(&"reduce".to_variant()), None);
    }

    #[test]
    fn reads_every_appearance_key_of_a_read_all_reply() {
        let appearance = appearance_of(&reply(&[
            ("accent-color", (0.2, 0.6, 1.0).to_variant()),
            ("contrast", 1u32.to_variant()),
            ("color-scheme", 1u32.to_variant()),
            ("reduced-motion", 0u32.to_variant()),
        ]));
        assert_eq!(
            appearance,
            Appearance {
                accent: Some("#3399FF".into()),
                high_contrast: Some(true),
                color_scheme: Some(ColorScheme::Dark),
                reduce_motion: Some(false),
            }
        );
    }

    #[test]
    fn merges_the_namespace_of_every_backend_with_the_first_winning() {
        let entry = |keys: &[(&str, glib::Variant)]| {
            let keys: HashMap<String, glib::Variant> = keys
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect();
            glib::Variant::from_dict_entry(&APPEARANCE.to_variant(), &keys.to_variant())
        };
        let entries = [
            entry(&[("color-scheme", 2u32.to_variant())]),
            entry(&[
                ("color-scheme", 1u32.to_variant()),
                ("reduced-motion", 1u32.to_variant()),
            ]),
        ];
        let entry_type = entries[0].type_().to_owned();
        let array = glib::Variant::array_from_iter_with_type(&entry_type, entries);
        let appearance = appearance_of(&glib::Variant::tuple_from_iter([array]));
        assert_eq!(appearance.color_scheme, Some(ColorScheme::Light));
        assert_eq!(appearance.reduce_motion, Some(true));
    }

    #[test]
    fn leaves_missing_and_mistyped_keys_unset() {
        let appearance = appearance_of(&reply(&[
            ("color-scheme", 0u32.to_variant()),
            ("contrast", "high".to_variant()),
        ]));
        assert_eq!(appearance, Appearance::default());
        assert_eq!(appearance_of(&().to_variant()), Appearance::default());
    }

    #[test]
    fn applies_only_the_reported_values() {
        let mut raw = RawSettings {
            system_high_contrast: true,
            ..Default::default()
        };
        Appearance {
            reduce_motion: Some(true),
            ..Default::default()
        }
        .apply(&mut raw);
        assert!(raw.system_high_contrast);
        assert_eq!(raw.system_reduce_motion, Some(true));
        assert_eq!(raw.color_scheme, None);
    }
}
