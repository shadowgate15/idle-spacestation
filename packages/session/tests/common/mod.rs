//! A pretend computer for tests to open the game on.

// Each test file compiles its own copy and uses only some of it.
#![allow(dead_code)]

use std::{
    any::Any,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use game::Action;
use session::{Clock, Session, Storage, StorageError, StorageKey};

/// Long after 1970, as it is on a real one.
const TODAY: Duration = Duration::from_secs(1_800_000_000);

/// A computer that keeps one save. Every copy of the game opened on it shares its save and time.
#[derive(Clone)]
pub struct Computer(Arc<Parts>);

struct Parts {
    text: Mutex<Option<String>>,
    trouble: Mutex<Trouble>,
    /// Whether some copy holds `Storage::lock`.
    is_locked: AtomicBool,
    /// How long it has been running.
    time: Mutex<Duration>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    None,
    /// The save can be read but not replaced, such as when the disk is full.
    CannotWrite,
    /// The save can't be read, though it may be there. Nothing stops it from being replaced.
    CannotRead,
}

impl Computer {
    pub fn new() -> Self {
        Self(Arc::new(Parts {
            text: Mutex::new(None),
            trouble: Mutex::new(Trouble::None),
            is_locked: AtomicBool::new(false),
            time: Mutex::new(Duration::ZERO),
        }))
    }

    /// One on which this text is where the save should be.
    pub fn with_save(text: &str) -> Self {
        let computer = Self::new();
        computer.put_save(Some(text));
        computer
    }

    pub fn open_game(&self) -> Copy {
        let storage = Arc::new(MemoryStorage {
            computer: self.clone(),
            save: Mutex::new(None),
        });
        let clock = PretendClock {
            computer: self.clone(),
            last_asked: Mutex::new(self.time()),
        };
        Copy {
            session: Session::open(storage.clone(), Arc::new(clock)),
            storage,
        }
    }

    /// What is saved, whether or not the game can reach it.
    pub fn saved(&self) -> Option<String> {
        self.0.text.lock().unwrap().clone()
    }

    pub fn put_save(&self, text: Option<&str>) {
        *self.0.text.lock().unwrap() = text.map(str::to_string);
    }

    pub fn set_trouble(&self, trouble: Trouble) {
        *self.0.trouble.lock().unwrap() = trouble;
    }

    fn has(&self, trouble: Trouble) -> bool {
        *self.0.trouble.lock().unwrap() == trouble
    }

    pub fn wait(&self, duration: Duration) {
        *self.0.time.lock().unwrap() += duration;
    }

    fn time(&self) -> Duration {
        *self.0.time.lock().unwrap()
    }
}

/// One running copy of the game. Dropping it closes the game without a last save.
pub struct Copy {
    pub session: Arc<Session>,
    storage: Arc<MemoryStorage>,
}

impl Copy {
    /// Saves as the platform does: every few seconds and when the game may be about to close.
    pub fn save(&self) {
        let save = self.storage.save.lock().unwrap();
        save.as_ref().expect("the session asked to be saved")();
    }

    /// The same, from a thread that isn't the interface's.
    pub fn save_from_another_thread(&self) {
        thread::scope(|scope| {
            scope.spawn(|| self.save());
        });
    }

    pub fn rename(&self, name: &str) {
        self.session.apply(Action::Rename { name }).unwrap();
    }

    pub fn name(&self) -> String {
        self.session.view().name
    }
}

struct MemoryStorage {
    computer: Computer,
    save: Mutex<Option<Box<dyn Fn() + Send>>>,
}

impl Storage for MemoryStorage {
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError> {
        assert_eq!(key, StorageKey::Station, "a session keeps only the station");
        if self.computer.has(Trouble::CannotRead) {
            return Err("the save is out of reach".into());
        }
        Ok(self.computer.saved())
    }

    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError> {
        assert_eq!(key, StorageKey::Station, "a session keeps only the station");
        assert!(
            self.computer.0.is_locked.load(Ordering::SeqCst),
            "another copy could have saved since this one looked"
        );
        if self.computer.has(Trouble::CannotWrite) {
            return Err("there is no room".into());
        }
        self.computer.put_save(Some(text));
        Ok(())
    }

    fn lock(&self) -> Box<dyn Any> {
        let is_locked = &self.computer.0.is_locked;
        while is_locked.swap(true, Ordering::SeqCst) {
            thread::yield_now();
        }
        Box::new(Locked(self.computer.clone()))
    }

    fn keep_saving(&self, _every: Duration, save: Box<dyn Fn() + Send>) {
        *self.save.lock().unwrap() = Some(save);
    }
}

struct Locked(Computer);

impl Drop for Locked {
    fn drop(&mut self) {
        self.0 .0.is_locked.store(false, Ordering::SeqCst);
    }
}

struct PretendClock {
    computer: Computer,
    last_asked: Mutex<Duration>,
}

impl Clock for PretendClock {
    fn take_elapsed(&self) -> Duration {
        let now = self.computer.time();
        let mut last_asked = self.last_asked.lock().unwrap();
        now - std::mem::replace(&mut *last_asked, now)
    }

    fn calendar(&self) -> Duration {
        TODAY + self.computer.time()
    }
}
