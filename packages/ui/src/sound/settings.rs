//! The player's choices about sound. They are stored apart from the station, so they outlast it.

use dioxus::logger::tracing;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use session::StorageKey;

use crate::storage::use_storage;

/// Phones pause an app that the player has left, so there the choice isn't offered.
pub const CAN_PLAY_IN_BACKGROUND: bool = !cfg!(any(target_os = "ios", target_os = "android"));

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SoundSettings {
    /// In percent.
    pub hum_volume: u8,
    /// In percent.
    pub event_volume: u8,
    pub is_muted: bool,
    /// Whether there is still sound when the game is out of sight.
    pub plays_in_background: bool,
}

impl Default for SoundSettings {
    fn default() -> Self {
        Self {
            // What the sounds were chosen at: see `loudness` in `engine.js`.
            hum_volume: 60,
            event_volume: 60,
            is_muted: false,
            plays_in_background: false,
        }
    }
}

/// Restores the player's choices and shares them with the components below.
pub fn use_sound_settings_provider() -> Signal<SoundSettings> {
    let storage = use_storage();

    use_context_provider(|| {
        let stored = storage.load(StorageKey::Sound).unwrap_or_else(|error| {
            tracing::error!("Couldn't read the sound settings: {error}");
            None
        });
        let settings = stored.and_then(|text| serde_json::from_str(&text).ok());
        Signal::new(settings.unwrap_or_default())
    })
}

/// The player's choices, and a way to store them after changing them.
pub fn use_sound_settings() -> (Signal<SoundSettings>, Callback) {
    let storage = use_storage();
    let settings: Signal<SoundSettings> = use_context();

    let store = use_callback(move |()| {
        let text = serde_json::to_string(&*settings.peek()).expect("settings can be written");
        if let Err(error) = storage.save(StorageKey::Sound, &text) {
            tracing::error!("Couldn't save the sound settings: {error}");
        }
    });
    (settings, store)
}
