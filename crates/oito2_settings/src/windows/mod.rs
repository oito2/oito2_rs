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

//! Windows sources: the accent color, the high-contrast preference, the
//! theme, the animations switch and the text size, through the Windows
//! Runtime.

#[cfg(feature = "watch")]
pub mod watch;

use windows::UI::ViewManagement::{AccessibilitySettings, UIColorType, UISettings};

use crate::{ColorScheme, RawSettings};

/// Reads the system accent color, the high-contrast preference, the color
/// scheme (dark when the system background color is dark), reduced motion
/// (the "Animation effects" switch turned off) and the text scale factor
/// ("Text size").
pub fn read() -> RawSettings {
    let settings = UISettings::new().ok();
    let color = |kind| {
        settings
            .as_ref()
            .and_then(|settings| settings.GetColorValue(kind).ok())
    };
    let system_accent =
        color(UIColorType::Accent).map(|c| format!("#{:02X}{:02X}{:02X}", c.R, c.G, c.B));
    let color_scheme = color(UIColorType::Background).map(|c| {
        if crate::color::is_light(c.R, c.G, c.B) {
            ColorScheme::Light
        } else {
            ColorScheme::Dark
        }
    });
    let system_high_contrast = AccessibilitySettings::new()
        .and_then(|settings| settings.HighContrast())
        .unwrap_or(false);
    let system_reduce_motion = settings
        .as_ref()
        .and_then(|settings| settings.AnimationsEnabled().ok())
        .map(|enabled| !enabled);
    let system_text_scale_factor = settings
        .as_ref()
        .and_then(|settings| settings.TextScaleFactor().ok())
        .filter(|factor| *factor > 0.0);
    let mut raw = RawSettings::default();
    raw.system_accent = system_accent;
    raw.system_high_contrast = system_high_contrast;
    raw.color_scheme = color_scheme;
    raw.system_reduce_motion = system_reduce_motion;
    raw.system_text_scale_factor = system_text_scale_factor;
    raw
}
