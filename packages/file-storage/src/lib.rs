//! Keeps the game's texts in files, for the platforms that have them.

use std::{
    any::Any,
    fs::{self, File},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use session::{Storage, StorageError, StorageKey};
use tempfile::NamedTempFile;

const FOLDER: &str = "idle-spacestation";

type Save = Box<dyn Fn() + Send>;

/// What the game asked for with `Storage::keep_saving`, until the app closes.
static SAVE: Mutex<Option<Save>> = Mutex::new(None);

fn save() -> MutexGuard<'static, Option<Save>> {
    SAVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Saves at once. Call it when the system may be about to stop the app without warning.
pub fn save_now() {
    if let Some(save) = &*save() {
        save();
    }
}

/// Saves for the last time. A save already under way finishes first, and none starts afterwards,
/// so closing can't cut one short.
pub fn save_on_exit() {
    let last_save = save().take();
    if let Some(save) = last_save {
        save();
    }
}

/// Keeps each text in a file of its own.
pub struct FileStorage {
    folder: Option<PathBuf>,
}

impl FileStorage {
    /// Uses a folder of its own in `app_data`, which is `None` if the system has no such place. The
    /// game then says that it can't save.
    pub fn new(app_data: Option<PathBuf>) -> Self {
        Self {
            folder: app_data.map(|app_data| app_data.join(FOLDER)),
        }
    }

    fn folder(&self) -> Result<&Path, StorageError> {
        let folder = self.folder.as_deref();
        folder.ok_or_else(|| "this device has no folder for app data".into())
    }

    /// Writes a new file and then swaps it in, so a crash can't leave half of one.
    fn write(&self, file_name: &str, bytes: &[u8]) -> Result<(), StorageError> {
        let folder = self.folder()?;
        fs::create_dir_all(folder)?;
        let mut file = NamedTempFile::new_in(folder)?;
        file.write_all(bytes)?;
        file.as_file().sync_all()?;
        file.persist(folder.join(file_name))?;
        Ok(())
    }

    fn lock_file(&self) -> Result<File, StorageError> {
        let folder = self.folder()?;
        fs::create_dir_all(folder)?;
        let file = File::create(folder.join("save.lock"))?;
        file.lock()?;
        Ok(file)
    }
}

impl Storage for FileStorage {
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError> {
        match fs::read(self.folder()?.join(file_name(key))) {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError> {
        self.write(file_name(key), text.as_bytes())
    }

    fn set_station_aside(&self, found_at: Duration) -> Result<(), StorageError> {
        // `load` gives damaged text only as well as it can, so this copies the file itself.
        let station = fs::read(self.folder()?.join(file_name(StorageKey::Station)))?;
        self.write(
            &format!("station-damaged-{}.json", found_at.as_millis()),
            &station,
        )
    }

    /// Locks a file that is only there for this. The system unlocks it if the app crashes. Where
    /// files can't be locked, saving without is still better than not saving.
    fn lock(&self) -> Box<dyn Any> {
        Box::new(self.lock_file().ok())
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

fn file_name(key: StorageKey) -> &'static str {
    match key {
        StorageKey::Station => "station.json",
        StorageKey::Appearance => "appearance.txt",
        StorageKey::Sound => "sound.json",
    }
}
