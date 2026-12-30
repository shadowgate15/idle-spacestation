use std::time::Duration;

use ui::{Storage, StorageError, StorageKey};

/// Keeps nothing: the game isn't made for mobile yet, so every session starts a new station.
pub struct MobileStorage;

impl Storage for MobileStorage {
    fn load(&self, _key: StorageKey) -> Result<Option<String>, StorageError> {
        Ok(None)
    }

    fn save(&self, _key: StorageKey, _text: &str) -> Result<(), StorageError> {
        Ok(())
    }

    fn keep_saving(&self, _every: Duration, _save: Box<dyn Fn() + Send>) {}
}
