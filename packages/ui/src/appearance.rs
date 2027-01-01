//! Whether the game is light or dark. It is stored apart from the station, so it outlasts it.

use dioxus::logger::tracing;
use dioxus::prelude::*;
use session::StorageKey;

use crate::storage::use_storage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    /// Whatever the player's system is set to.
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// What it is called in storage and in `theme.css`.
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|appearance| appearance.name() == name)
    }
}

/// Restores the player's choice and shares it with the components below.
pub fn use_appearance_provider() -> Signal<Appearance> {
    let storage = use_storage();

    use_context_provider(|| {
        let stored = storage
            .load(StorageKey::Appearance)
            .unwrap_or_else(|error| {
                tracing::error!("Couldn't read the appearance: {error}");
                None
            });
        let appearance = stored.and_then(|name| Appearance::from_name(&name));
        Signal::new(appearance.unwrap_or_default())
    })
}

/// The player's choice, and a way to change and store it.
pub fn use_appearance() -> (Signal<Appearance>, Callback<Appearance>) {
    let storage = use_storage();
    let mut appearance: Signal<Appearance> = use_context();

    let choose = use_callback(move |choice: Appearance| {
        appearance.set(choice);
        if let Err(error) = storage.save(StorageKey::Appearance, choice.name()) {
            tracing::error!("Couldn't save the appearance: {error}");
        }
    });
    (appearance, choose)
}
