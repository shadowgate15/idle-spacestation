use std::{any::Any, error::Error, time::Duration};

pub type StorageError = Box<dyn Error>;

/// Names a text that is stored on its own, apart from the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKey {
    Station,
    /// Light or dark. It is the player's choice rather than the station's, so it is kept apart.
    Appearance,
    /// Volumes and the like, kept apart for the same reason.
    Sound,
}

/// Each platform's way of keeping text between sessions. The text is for whoever saved it
/// to interpret.
pub trait Storage: Send + Sync {
    /// The text last saved, or `None` if there is none. Fails only if that can't be found out:
    /// text that is there but damaged is returned as well as it can be.
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError>;

    /// Replaces the text. If this fails, the text saved before is still there.
    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError>;

    /// Keeps a copy of the station's text, exactly as it is, where no save replaces it. `found_at`
    /// tells it apart from any other, as the time since the start of 1970: the same one again
    /// replaces the copy.
    fn set_station_aside(&self, found_at: Duration) -> Result<(), StorageError>;

    /// Keeps other running copies of the game waiting at this same call until the result is
    /// dropped, so that none can save between another's look at the save and its own.
    fn lock(&self) -> Box<dyn Any>;

    /// Arranges for `save` to run this often, and whenever the game may be about to close. It must
    /// not rely on Dioxus: components and signals may be stalled the whole time, or already gone.
    fn keep_saving(&self, every: Duration, save: Box<dyn Fn() + Send>);
}
