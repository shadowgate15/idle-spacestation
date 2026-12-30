use std::{
    cell::RefCell,
    fs,
    io::{ErrorKind, Write},
    path::PathBuf,
};

use tempfile::NamedTempFile;
use ui::{Storage, StorageError, StorageKey};

const FOLDER: &str = "idle-spacestation";

thread_local! {
    /// Dioxus runs components and the window's events on the same thread.
    static ON_EXIT: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Runs what the game asked for with `Storage::on_exit`.
pub fn save_on_exit() {
    ON_EXIT.with_borrow(|save| {
        if let Some(save) = save {
            save();
        }
    });
}

/// Keeps each text in a file of its own, in the user's app data.
pub struct DesktopStorage;

impl Storage for DesktopStorage {
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError> {
        match fs::read(folder()?.join(file_name(key))) {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Writes a new file and then swaps it in, so a crash can't leave half a save.
    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError> {
        let folder = folder()?;
        fs::create_dir_all(&folder)?;
        let mut file = NamedTempFile::new_in(&folder)?;
        file.write_all(text.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(folder.join(file_name(key)))?;
        Ok(())
    }

    fn on_exit(&self, save: Box<dyn Fn()>) {
        ON_EXIT.set(Some(save));
    }
}

fn folder() -> Result<PathBuf, StorageError> {
    let data = dirs::data_dir().ok_or("this computer has no folder for app data")?;
    Ok(data.join(FOLDER))
}

fn file_name(key: StorageKey) -> &'static str {
    match key {
        StorageKey::Station => "station.json",
        StorageKey::Appearance => "appearance.txt",
    }
}
