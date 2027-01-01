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
use session::{Clock, Moment, NewerSave, Session, Storage, StorageError, StorageKey};

/// What the calendar shows when the computer is new. Long after 1970, as it is on a real one.
const TODAY: Duration = Duration::from_secs(1_800_000_000);

/// A computer that keeps one save. Every copy of the game opened on it shares its save and time.
#[derive(Clone)]
pub struct Computer(Arc<Parts>);

struct Parts {
    text: Mutex<Option<String>>,
    /// The saves that were set aside, oldest first.
    set_aside: Mutex<Vec<String>>,
    trouble: Mutex<Trouble>,
    /// Whether some copy holds `Storage::lock`.
    is_locked: AtomicBool,
    time: Mutex<Moment>,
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
            set_aside: Mutex::new(Vec::new()),
            trouble: Mutex::new(Trouble::None),
            is_locked: AtomicBool::new(false),
            time: Mutex::new(Moment {
                timer: Duration::ZERO,
                calendar: TODAY,
            }),
        }))
    }

    /// One on which this text is where the save should be.
    pub fn with_save(text: &str) -> Self {
        let computer = Self::new();
        computer.put_save(Some(text));
        computer
    }

    pub fn open_game(&self) -> Copy {
        self.try_to_open_game()
            .unwrap_or_else(|NewerSave| panic!("the save is from a newer version"))
    }

    pub fn try_to_open_game(&self) -> Result<Copy, NewerSave> {
        let storage = Arc::new(MemoryStorage {
            computer: self.clone(),
            save: Mutex::new(None),
        });
        let clock = PretendClock {
            computer: self.clone(),
            opened: self.time().timer,
        };
        let session = Session::open(storage.clone(), Arc::new(clock))?;
        Ok(Copy { session, storage })
    }

    /// What is saved, whether or not the game can reach it.
    pub fn saved(&self) -> Option<String> {
        self.0.text.lock().unwrap().clone()
    }

    pub fn set_aside(&self) -> Vec<String> {
        self.0.set_aside.lock().unwrap().clone()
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

    /// Lets time pass, whether or not the game is open.
    pub fn wait(&self, duration: Duration) {
        self.0.time.lock().unwrap().timer += duration;
        self.sleep(duration);
    }

    /// The same, but asleep, which stops the timer as it does on many real computers.
    pub fn sleep(&self, duration: Duration) {
        self.0.time.lock().unwrap().calendar += duration;
    }

    pub fn put_calendar_back(&self, by: Duration) {
        self.0.time.lock().unwrap().calendar -= by;
    }

    fn time(&self) -> Moment {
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

    fn set_station_aside(&self, _: Duration) -> Result<(), StorageError> {
        assert!(
            self.computer.0.is_locked.load(Ordering::SeqCst),
            "another copy could have saved since this one looked"
        );
        if self.computer.has(Trouble::CannotWrite) {
            return Err("there is no room".into());
        }
        let text = self.computer.saved().expect("something is saved");
        self.computer.0.set_aside.lock().unwrap().push(text);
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
    /// The computer's timer when this copy was opened. A copy's own timer starts then, so it says
    /// nothing about the time before.
    opened: Duration,
}

impl Clock for PretendClock {
    fn now(&self) -> Moment {
        let Moment { timer, calendar } = self.computer.time();
        Moment {
            timer: timer - self.opened,
            calendar,
        }
    }
}
