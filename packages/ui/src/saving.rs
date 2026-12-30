//! Resuming the station and saving it. Where saves are kept differs by platform, so each platform
//! crate supplies a [`Storage`].

use std::{
    cell::{Cell, RefCell},
    error::Error,
    rc::Rc,
    time::Duration,
};

use dioxus::logger::tracing;
use dioxus::prelude::*;
use game::{suggested_name, Station};
use web_time::SystemTime;

use crate::clock::{use_clock, Clock};

const SAVE_EVERY: Duration = Duration::from_secs(5);

pub type StorageError = Box<dyn Error>;

/// Names a text that is stored on its own, apart from the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageKey {
    Station,
    /// Light or dark. It is the player's choice rather than the station's, so it is kept apart.
    Appearance,
}

/// Each platform's way of keeping text between sessions. The text is `game`'s to interpret.
pub trait Storage {
    /// The text last saved, or `None` if there is none. Fails only if that can't be found out:
    /// text that is there but damaged is returned as well as it can be.
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError>;

    /// Replaces the text. If this fails, the text saved before is still there.
    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError>;

    /// Arranges for `save` to run whenever the game may be about to close. Components and
    /// signals may be gone by then.
    fn on_exit(&self, save: Box<dyn Fn()>);
}

/// Gives the game its storage. Call it in a component above `GameScreen`.
pub fn use_storage_provider<S: Storage + 'static>(storage: S) {
    use_context_provider(|| Rc::new(storage) as Rc<dyn Storage>);
}

pub(crate) fn use_storage() -> Rc<dyn Storage> {
    use_context()
}

const OUT_OF_REACH: &str =
    "I can't reach the place my save is kept. This is a new station, and it won't be saved.";
const NOT_SAVING: &str =
    "I can't save. I will keep trying, but if you close me now, anything since my last save is lost.";

/// The station to play, which stays saved for as long as the game runs.
#[derive(Clone)]
pub struct SavedStation {
    pub station: Rc<RefCell<Station>>,
    /// What to tell the player about their save.
    pub notice: Signal<Option<String>>,
    /// Call it when a new station has replaced this one, to replace the save as well.
    pub on_replaced: Rc<dyn Fn()>,
}

pub fn use_saved_station() -> SavedStation {
    let storage = use_storage();
    let clock = use_clock();

    use_hook(|| {
        let resumed = resume(&*storage);
        let station = Rc::new(RefCell::new(resumed.station));
        let notice = Signal::new(resumed.notice);
        let on_replaced: Rc<dyn Fn()> = if resumed.can_save {
            Rc::new(keep_saved(station.clone(), storage, clock, notice))
        } else {
            // The player may have dismissed this, but it is just as true of the next station.
            Rc::new(move || {
                let mut notice = notice;
                notice.set(Some(OUT_OF_REACH.to_string()));
            })
        };
        SavedStation {
            station,
            notice,
            on_replaced,
        }
    })
}

/// A station that has just woken, with a suggested name.
pub fn new_station() -> Station {
    // The moment it is made is random enough, and the next second suggests another name.
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    Station::new(suggested_name(now.as_secs()))
}

struct Resumed {
    station: Station,
    notice: Option<String>,
    can_save: bool,
}

fn resume(storage: &dyn Storage) -> Resumed {
    let (station, notice, can_save) = match storage.load(StorageKey::Station) {
        Ok(None) => (new_station(), None, true),
        Ok(Some(text)) => match Station::load(&text) {
            Ok(station) => (station, None, true),
            Err(error) => (new_station(), Some(error.to_string()), true),
        },
        // There may be a good save that is only out of reach for now, so it isn't replaced.
        Err(error) => {
            tracing::error!("Couldn't read the save: {error}");
            (new_station(), Some(OUT_OF_REACH.to_string()), false)
        }
    };
    Resumed {
        station,
        notice,
        can_save,
    }
}

/// Saves the station every few seconds, and whenever the game may be about to close. When saving
/// stops working the player is told once, and what they were told goes when it works again. Returns
/// what to call when a new station replaces this one.
fn keep_saved(
    station: Rc<RefCell<Station>>,
    storage: Rc<dyn Storage>,
    clock: Rc<dyn Clock>,
    notice: Signal<Option<String>>,
) -> impl Fn() {
    let save = {
        let station = station.clone();
        let storage = storage.clone();
        move || {
            let saved = storage.save(StorageKey::Station, &station.borrow().save());
            if let Err(error) = &saved {
                tracing::error!("Couldn't save the station: {error}");
            }
            saved.is_ok()
        }
    };

    storage.on_exit(Box::new({
        let save = save.clone();
        let clock = clock.clone();
        move || {
            // Time the game hasn't caught up with yet would otherwise be lost.
            station.borrow_mut().advance(clock.take_elapsed());
            save();
        }
    }));

    let is_working = Rc::new(Cell::new(true));
    let save_and_tell = {
        let is_working = is_working.clone();
        move || {
            let mut notice = notice;
            let worked = save();
            if is_working.replace(worked) == worked {
                return;
            }
            if !worked {
                notice.set(Some(NOT_SAVING.to_string()));
            } else if notice.peek().as_deref() == Some(NOT_SAVING) {
                notice.set(None);
            }
        }
    };

    spawn({
        let save_and_tell = save_and_tell.clone();
        async move {
            loop {
                clock.sleep(SAVE_EVERY).await;
                save_and_tell();
            }
        }
    });

    move || {
        // Nothing said about the last station's save is about this one, so start afresh.
        let mut notice = notice;
        notice.set(None);
        is_working.set(true);
        save_and_tell();
    }
}
