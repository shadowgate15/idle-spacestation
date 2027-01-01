use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use game::{
    another_name, suggested_name, Absence, Action, Event, LoadError, Refusal, Station, View,
};

use crate::{
    clock::{Clock, Moment},
    copied_station::{self, CopiedStation, CopiedStationError},
    live_station::LiveStation,
    lock::lock,
    notice::{Notice, Standing},
    storage::{Storage, StorageError, StorageKey},
};

const SAVE_EVERY: Duration = Duration::from_secs(5);

/// The save is from a newer version of the game than this, so nothing was opened and the save is as
/// it was. The player can carry on once the game is updated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewerSave;

/// One sitting of play, from opening the game to closing it. The station in it stays saved for as
/// long as the game runs. Any thread may use it.
pub struct Session {
    station: LiveStation,
    storage: Arc<dyn Storage>,
    clock: Arc<dyn Clock>,
    /// By the calendar. It names a save set aside, so that trying again doesn't make another copy.
    opened_at: Duration,
    /// The text of this copy's last save, or `None` before its first. It stays locked during a
    /// save, so that an earlier one can't finish last.
    last_saved: Mutex<Option<String>>,
    /// Saving only records how it went, because the interface may be stalled. The player is told
    /// when the interface asks for the notice.
    standing: Mutex<Standing>,
    notice: Mutex<Notice>,
}

impl Session {
    /// Resumes the saved station, or starts a new one, and has the storage keep it saved.
    pub fn open(storage: Arc<dyn Storage>, clock: Arc<dyn Clock>) -> Result<Arc<Self>, NewerSave> {
        // Time before this moment is what the save missed, and time after it is measured from here.
        let now = clock.now();
        let resumed = resume(&*storage, now)?;
        let session = Arc::new(Self {
            station: LiveStation::new(resumed.station, clock.clone(), now),
            storage: storage.clone(),
            clock,
            opened_at: now.calendar,
            last_saved: Mutex::new(None),
            standing: Mutex::new(resumed.standing),
            notice: Mutex::new(Notice::new(resumed.notice)),
        });
        session.station.catch_up_from_before(resumed.closed_for);
        // Whichever copy of the game was opened last has the save, so take it at once.
        session.save();
        storage.keep_saving(SAVE_EVERY, {
            let session = session.clone();
            Box::new(move || session.save())
        });
        Ok(session)
    }

    /// Runs the station for the time that has passed. Call it often while the player is there.
    /// Saving does the same, so the station misses nothing if this isn't called for a while.
    pub fn catch_up(&self) {
        self.station.catch_up();
    }

    /// How long the game has been open, with any time that the computer was asleep.
    pub fn open_for(&self) -> Duration {
        self.station.open_for()
    }

    /// What the player can know about the station, as it was last caught up.
    pub fn view(&self) -> View {
        self.station.lock().view()
    }

    pub fn apply(&self, action: Action) -> Result<(), Refusal> {
        self.station.lock().apply(action)
    }

    /// Whether an action is allowed now.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.station.lock().check(action)
    }

    /// Runs the station for time that hasn't passed, to skip ahead while developing.
    pub fn advance(&self, elapsed: Duration) {
        self.station.lock().advance(elapsed);
    }

    /// What has happened since this was last called. Each event is reported once.
    pub fn take_events(&self) -> Vec<Event> {
        self.station.lock().take_events()
    }

    /// What the station did while the player was away, until they dismiss it.
    pub fn absence(&self) -> Option<Absence> {
        self.station.absence()
    }

    pub fn dismiss_absence(&self) {
        self.station.dismiss_absence();
    }

    /// What the player needs to be told about their save, until they dismiss it. Ask again after
    /// catching up, since saving may have stopped working, or work again.
    pub fn notice(&self) -> Option<String> {
        lock(&self.notice).tell(self.standing())
    }

    pub fn dismiss_notice(&self) {
        lock(&self.notice).dismiss();
    }

    /// A name to suggest for the station that this one launches.
    pub fn name_to_suggest(&self) -> &'static str {
        another_name(name_choice(self.clock.now()), &self.view().name)
    }

    /// The station as text for the player to take to another device, where
    /// [`read_copied`](Self::read_copied) reads it. It is as short as it can be and survives being
    /// sent in a message.
    pub fn copy_station(&self) -> String {
        copied_station::write(&self.station.save())
    }

    /// The station in text that the player pasted, which may have more around it. This changes
    /// nothing: the player decides whether it [takes this one's place](Self::replace_station).
    pub fn read_copied(&self, text: &str) -> Result<CopiedStation, CopiedStationError> {
        copied_station::read(text, self.clock.now())
    }

    /// Replaces the station with a copied one, and the save as well if it is this copy's to replace.
    /// The time since it was copied is an absence, as if it had been saved here.
    pub fn replace_station(&self, copied: CopiedStation) {
        self.replace(copied.station, Some(copied.copied_at));
    }

    /// Replaces the station with a new one, and the save as well if it is this copy's to replace.
    pub fn start_over(&self) {
        self.replace(new_station(self.clock.now()), None);
    }

    fn replace(&self, station: Station, left_at: Option<Duration>) {
        self.station.replace(station, left_at);
        // Nothing said about the last station's save is about this one, so start afresh. The
        // player may have dismissed something that is just as true of the new one.
        *lock(&self.notice) = Notice::new(None);
        self.save();
    }

    fn save(&self) {
        let mut last_saved = lock(&self.last_saved);
        if matches!(self.standing(), Standing::OutOfReach | Standing::TakenOver) {
            return;
        }
        let text = self.station.save();
        let standing = self
            .save_unless_taken_over(&mut last_saved, text)
            .unwrap_or_else(|error| {
                tracing::error!("Couldn't save the station: {error}");
                Standing::Failing
            });
        *lock(&self.standing) = standing;
    }

    /// The first save takes the save over from any other copy of the game, except one of a newer
    /// version that has saved since this one opened. After that, finding anything but this copy's
    /// own last save means that a newer one has done the same.
    ///
    /// Only the first save can find one that can't be used. That is set aside before it is replaced,
    /// because a later version, or a person, may still get something out of it.
    fn save_unless_taken_over(
        &self,
        last_saved: &mut Option<String>,
        text: String,
    ) -> Result<Standing, StorageError> {
        let _others_wait = self.storage.lock();
        // A save that is gone, such as when the browser's data is cleared, is nobody's.
        if let Some(found) = self.storage.load(StorageKey::Station)? {
            match last_saved {
                Some(last_saved) if found != *last_saved => return Ok(Standing::TakenOver),
                Some(_) => {}
                None => match Station::load(&found) {
                    Ok(_) => {}
                    Err(LoadError::Newer) => return Ok(Standing::TakenOver),
                    // If no copy can be kept, this fails and the save stays as it is.
                    Err(LoadError::Unreadable | LoadError::Incompatible) => {
                        self.storage.set_station_aside(self.opened_at)?;
                    }
                },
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

/// A station that has just woken, with a suggested name.
fn new_station(now: Moment) -> Station {
    Station::new(suggested_name(name_choice(now)))
}

/// Picks one of the names there are to suggest. The moment is random enough, and the next second
/// picks another.
fn name_choice(now: Moment) -> u64 {
    now.calendar.as_secs()
}

struct Resumed {
    station: Station,
    /// How long ago it was saved, as far as is known.
    closed_for: Duration,
    /// What was wrong with the save, if it has to be replaced.
    notice: Option<String>,
    standing: Standing,
}

fn resume(storage: &dyn Storage, now: Moment) -> Result<Resumed, NewerSave> {
    let mut closed_for = Duration::ZERO;
    let (station, notice, standing) = match storage.load(StorageKey::Station) {
        Ok(None) => (new_station(now), None, Standing::Working),
        Ok(Some(text)) => match Station::load(&text) {
            Ok(mut station) => {
                // Without this the first save could be the same as the one it replaces, and the
                // copy that wrote that one wouldn't notice it had been taken over.
                station.advance(Duration::from_nanos(1));
                // The computer's clock may have been put back since.
                closed_for = game::saved_at(&text)
                    .map(|saved_at| now.calendar.saturating_sub(saved_at))
                    .unwrap_or_default();
                (station, None, Standing::Working)
            }
            Err(LoadError::Newer) => return Err(NewerSave),
            Err(error @ (LoadError::Unreadable | LoadError::Incompatible)) => {
                (new_station(now), Some(error.to_string()), Standing::Working)
            }
        },
        Err(error) => {
            tracing::error!("Couldn't read the save: {error}");
            (new_station(now), None, Standing::OutOfReach)
        }
    };
    Ok(Resumed {
        station,
        closed_for,
        notice,
        standing,
    })
}
