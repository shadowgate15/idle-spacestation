use std::{
    any::Any,
    fs::{self, File},
    io::{ErrorKind, Write},
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use tempfile::NamedTempFile;
use ui::{Storage, StorageError, StorageKey};

const FOLDER: &str = "idle-spacestation";

type Save = Box<dyn Fn() + Send>;

/// What the game asked for with `Storage::keep_saving`, until the app closes.
static SAVE: Mutex<Option<Save>> = Mutex::new(None);

fn save() -> MutexGuard<'static, Option<Save>> {
    SAVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Saves for the last time. A save already under way finishes first, and none starts afterwards,
/// so closing can't cut one short.
pub fn save_on_exit() {
    let last_save = save().take();
    if let Some(save) = last_save {
        save();
    }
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

    /// Locks a file that is only there for this. The system unlocks it if the app crashes. Where
    /// files can't be locked, saving without is still better than not saving.
    fn lock(&self) -> Box<dyn Any> {
        Box::new(lock_file().ok())
    }

    /// Saves on a thread of its own. Dioxus stops running every future while it waits for a
    /// hidden window to acknowledge an edit, which can take minutes.
    fn keep_saving(&self, every: Duration, new_save: Save) {
        *save() = Some(new_save);
        thread::spawn(move || loop {
            thread::sleep(every);
            match &*save() {
                Some(save) => save(),
                None => break,
            }
        });
    }
}

fn lock_file() -> Result<File, StorageError> {
    let folder = folder()?;
    fs::create_dir_all(&folder)?;
    let file = File::create(folder.join("save.lock"))?;
    file.lock()?;
    Ok(file)
}

fn folder() -> Result<PathBuf, StorageError> {
    let data = dirs::data_dir().ok_or("this computer has no folder for app data")?;
    Ok(data.join(FOLDER))
}

fn file_name(key: StorageKey) -> &'static str {
    match key {
        StorageKey::Station => "station.json",
        StorageKey::Appearance => "appearance.txt",
        StorageKey::Sound => "sound.json",
    }
}
