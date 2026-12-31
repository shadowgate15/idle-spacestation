//! Resuming the station and saving it. Where saves are kept differs by platform, so each platform
//! crate supplies a [`Storage`].

use std::{
    any::Any,
    cell::Cell,
    error::Error,
    rc::Rc,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use dioxus::logger::tracing;
use dioxus::prelude::*;
use game::{suggested_name, Station};

use crate::clock::{calendar_time, use_clock};
use crate::live_station::LiveStation;

const SAVE_EVERY: Duration = Duration::from_secs(5);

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

    /// Keeps other running copies of the game waiting at this same call until the result is
    /// dropped, so that none can save between another's look at the save and its own.
    fn lock(&self) -> Box<dyn Any>;

    /// Arranges for `save` to run this often, and whenever the game may be about to close. It must
    /// not rely on Dioxus: components and signals may be stalled the whole time, or already gone.
    fn keep_saving(&self, every: Duration, save: Box<dyn Fn() + Send>);
}

/// Gives the game its storage. Call it in a component above `GameScreen`.
pub fn use_storage_provider<S: Storage + 'static>(storage: S) {
    use_context_provider(|| Arc::new(storage) as Arc<dyn Storage>);
}

pub(crate) fn use_storage() -> Arc<dyn Storage> {
    use_context()
}

const OUT_OF_REACH: &str =
    "I can't reach the place my save is kept. This is a new station, and it won't be saved.";
const NOT_SAVING: &str =
    "I can't save. I will keep trying, but if you close me now, anything since my last save is lost.";
const TAKEN_OVER: &str =
    "A newer copy of me is open, and it has my save. Nothing that happens here is saved any more.";

/// How saving the station is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Working,
    /// The last save failed, and the next may not.
    Failing,
    /// The save couldn't be read. It may be a good one that is only out of reach for now, so it is
    /// never replaced.
    OutOfReach,
    /// Another copy of the game has saved since this one did. It was opened later, so the save is
    /// its own from then on.
    TakenOver,
}

impl Standing {
    /// What the player needs to be told about it.
    fn notice(self) -> Option<&'static str> {
        match self {
            Standing::Working => None,
            Standing::Failing => Some(NOT_SAVING),
            Standing::OutOfReach => Some(OUT_OF_REACH),
            Standing::TakenOver => Some(TAKEN_OVER),
        }
    }
}

/// Saves the station, from whichever thread asks. It says nothing to the player itself, because
/// the interface may be stalled.
struct Saver {
    station: Arc<LiveStation>,
    storage: Arc<dyn Storage>,
    /// The text of this copy's last save, or `None` before its first. It stays locked during a
    /// save, so that an earlier one can't finish last.
    last_saved: Mutex<Option<String>>,
    standing: Mutex<Standing>,
}

impl Saver {
    fn save(&self) {
        let mut last_saved = lock(&self.last_saved);
        if matches!(self.standing(), Standing::OutOfReach | Standing::TakenOver) {
            return;
        }
        self.station.catch_up();
        let text = self.station.lock().save_at(calendar_time());
        let standing = self
            .save_unless_taken_over(&mut last_saved, text)
            .unwrap_or_else(|error| {
                tracing::error!("Couldn't save the station: {error}");
                Standing::Failing
            });
        *lock(&self.standing) = standing;
    }

    /// The first save takes the save over from any other copy of the game. After that, finding
    /// anything but this copy's own last save means that a newer one has done the same.
    fn save_unless_taken_over(
        &self,
        last_saved: &mut Option<String>,
        text: String,
    ) -> Result<Standing, StorageError> {
        let _others_wait = self.storage.lock();
        if last_saved.is_some() {
            let found = self.storage.load(StorageKey::Station)?;
            // A save that is gone, such as when the browser's data is cleared, is nobody's.
            if found.is_some() && found != *last_saved {
                return Ok(Standing::TakenOver);
            }
        }
        self.storage.save(StorageKey::Station, &text)?;
        *last_saved = Some(text);
        Ok(Standing::Working)
    }

    fn standing(&self) -> Standing {
        *lock(&self.standing)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The station to play, which stays saved for as long as the game runs.
#[derive(Clone)]
pub struct SavedStation {
    pub station: Arc<LiveStation>,
    /// What to tell the player about their save.
    pub notice: Signal<Option<String>>,
    saver: Arc<Saver>,
    /// The standing that the player was last told about.
    told: Rc<Cell<Standing>>,
}

impl SavedStation {
    /// Tells the player when saving stops working, once, and takes it back when it works again.
    pub fn tell(&self) {
        let mut notice = self.notice;
        let standing = self.saver.standing();
        let told = self.told.replace(standing);
        if told == standing {
            return;
        }
        if let Some(text) = standing.notice() {
            notice.set(Some(text.to_string()));
        } else if notice.peek().as_deref() == told.notice() {
            notice.set(None);
        }
    }

    /// Call it when a new station has replaced this one, to replace the save as well.
    pub fn on_replaced(&self) {
        // Nothing said about the last station's save is about this one, so start afresh. The
        // player may have dismissed something that is just as true of the new one.
        let mut notice = self.notice;
        notice.set(None);
        self.told.set(Standing::Working);
        self.saver.save();
        self.tell();
    }
}

pub fn use_saved_station() -> SavedStation {
    let storage = use_storage();
    let clock = use_clock();

    use_hook(|| {
        let resumed = resume(&*storage);
        let station = Arc::new(LiveStation::new(resumed.station, clock));
        station.catch_up_from_before(resumed.closed_for);
        let saver = Arc::new(Saver {
            station: station.clone(),
            storage: storage.clone(),
            last_saved: Mutex::new(None),
            standing: Mutex::new(resumed.standing),
        });
        // Whichever copy of the game was opened last has the save, so take it at once.
        saver.save();
        storage.keep_saving(SAVE_EVERY, {
            let saver = saver.clone();
            Box::new(move || saver.save())
        });

        let saved = SavedStation {
            station,
            notice: Signal::new(resumed.notice),
            saver,
            told: Rc::new(Cell::new(Standing::Working)),
        };
        saved.tell();
        saved
    })
}

/// A station that has just woken, with a suggested name.
pub fn new_station() -> Station {
    Station::new(suggested_name(name_choice()))
}

/// Picks one of the names there are to suggest. The moment is random enough, and the next second
/// picks another.
pub fn name_choice() -> u64 {
    calendar_time().as_secs()
}

struct Resumed {
    station: Station,
    /// How long ago it was saved, as far as is known.
    closed_for: Duration,
    /// What was wrong with the save, if it has to be replaced.
    notice: Option<String>,
    standing: Standing,
}

fn resume(storage: &dyn Storage) -> Resumed {
    let mut closed_for = Duration::ZERO;
    let (station, notice, standing) = match storage.load(StorageKey::Station) {
        Ok(None) => (new_station(), None, Standing::Working),
        Ok(Some(text)) => match Station::load(&text) {
            Ok(mut station) => {
                // Without this the first save could be the same as the one it replaces, and the
                // copy that wrote that one wouldn't notice it had been taken over.
                station.advance(Duration::from_nanos(1));
                // The computer's clock may have been put back since.
                closed_for = game::saved_at(&text)
                    .map(|saved_at| calendar_time().saturating_sub(saved_at))
                    .unwrap_or_default();
                (station, None, Standing::Working)
            }
            Err(error) => (new_station(), Some(error.to_string()), Standing::Working),
        },
        Err(error) => {
            tracing::error!("Couldn't read the save: {error}");
            (new_station(), None, Standing::OutOfReach)
        }
    };
    Resumed {
        station,
        closed_for,
        notice,
        standing,
    }
}
