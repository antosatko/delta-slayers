//! Saves `PlayerSettings` to `settings.txt` whenever they change and loads
//! them at startup. The file has one `name=value` line per setting; missing,
//! unknown, or invalid lines keep the default, and values are clamped to
//! their allowed ranges, so a hand-edited or older file still loads.

use bevy::prelude::*;

use crate::app::storage::{DataFile, Storage};

use super::player::{PlayerSettings, UI_SCALE_RANGE, ZOOM_SPEED_RANGE};

const VERSION: u32 = 1;

fn to_text(settings: &PlayerSettings) -> String {
    format!(
        "version={VERSION}\n\
         zoom-speed={}\n\
         camera-auto-lock={}\n\
         navigation={}\n\
         auto-pickup-bundles={}\n\
         ui-scale={}\n",
        settings.camera_zoom_speed,
        settings.camera_auto_lock,
        settings.navigation_enabled,
        settings.auto_pickup_bundles,
        settings.ui_scale,
    )
}

fn from_text(text: &str) -> PlayerSettings {
    let mut settings = PlayerSettings::default();
    let number = |value: &str, range: &std::ops::RangeInclusive<f32>| {
        value
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(*range.start(), *range.end()))
    };
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match name.trim() {
            "zoom-speed" => {
                if let Some(value) = number(value, &ZOOM_SPEED_RANGE) {
                    settings.camera_zoom_speed = value;
                }
            }
            "ui-scale" => {
                if let Some(value) = number(value, &UI_SCALE_RANGE) {
                    settings.ui_scale = value;
                }
            }
            "camera-auto-lock" => {
                if let Ok(value) = value.parse() {
                    settings.camera_auto_lock = value;
                }
            }
            "navigation" => {
                if let Ok(value) = value.parse() {
                    settings.navigation_enabled = value;
                }
            }
            "auto-pickup-bundles" => {
                if let Ok(value) = value.parse() {
                    settings.auto_pickup_bundles = value;
                }
            }
            _ => {}
        }
    }
    settings
}

/// Loads saved settings at startup; a missing or unreadable file keeps the
/// defaults.
pub(super) fn load_settings(mut settings: ResMut<PlayerSettings>, storage: Res<Storage>) {
    match storage.read(DataFile::Settings) {
        Ok(Some(text)) => *settings = from_text(&text),
        Ok(None) => {}
        Err(error) => warn!(
            "Could not read {}: {error}",
            storage.path(DataFile::Settings).display()
        ),
    }
}

/// Saves settings whenever they change after startup.
pub(super) fn save_settings(settings: Res<PlayerSettings>, storage: Res<Storage>) {
    if !settings.is_changed() || settings.is_added() {
        return;
    }
    if let Err(error) = storage.write(DataFile::Settings, &to_text(&settings)) {
        warn!(
            "Could not save {}: {error}",
            storage.path(DataFile::Settings).display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_through_the_file_text() {
        let settings = PlayerSettings {
            camera_zoom_speed: 1.75,
            camera_auto_lock: false,
            navigation_enabled: false,
            auto_pickup_bundles: true,
            ui_scale: 1.25,
        };

        assert_eq!(from_text(&to_text(&settings)), settings);
    }

    #[test]
    fn missing_invalid_and_out_of_range_values_are_safe() {
        let settings = from_text("navigation=maybe\nui-scale=9\nzoom-speed=NaN\nunknown=1\n");

        assert_eq!(settings.ui_scale, *UI_SCALE_RANGE.end());
        assert_eq!(
            settings.camera_zoom_speed,
            PlayerSettings::default().camera_zoom_speed
        );
        assert!(settings.navigation_enabled);
    }
}
