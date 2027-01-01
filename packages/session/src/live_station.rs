use std::{
    sync::{Arc, Mutex, MutexGuard},
    time::Duration,
};

use game::{Absence, Station};

use crate::{
    clock::{Clock, Moment, Stopwatch},
    lock::lock,
};

/// The station being played, and what says how much time it has yet to live through. The interface
/// and saving share it. Saving may happen on a thread of its own, which then keeps the time while
/// the interface is stalled.
pub struct LiveStation {
    station: Mutex<Station>,
    /// What the station did while the player was away, until they have seen it.
    absence: Mutex<Option<Absence>>,
    stopwatch: Stopwatch,
}

impl LiveStation {
    /// The station lives through the time from `now` on.
    pub fn new(station: Station, clock: Arc<dyn Clock>, now: Moment) -> Self {
        Self {
            station: Mutex::new(station),
            absence: Mutex::new(None),
            stopwatch: Stopwatch::start(clock, now),
        }
    }

    /// The station as it was last caught up. Don't hold it for longer than one use.
    pub fn lock(&self) -> MutexGuard<'_, Station> {
        lock(&self.station)
    }

    /// Runs the station for the time that has passed since this was last called.
    pub fn catch_up(&self) {
        // The time is taken with the station locked, so that it can't go to a replacement.
        let mut station = self.lock();
        self.pass(&mut station, self.stopwatch.lap().lasted);
    }

    /// The station as text, caught up to the very moment that the text says it was saved.
    pub fn save(&self) -> String {
        let mut station = self.lock();
        let lap = self.stopwatch.lap();
        self.pass(&mut station, lap.lasted);
        station.save_at(lap.ended.calendar)
    }

    /// How long ago this was made, whether or not the station has caught up.
    pub fn open_for(&self) -> Duration {
        self.stopwatch.total()
    }

    /// Runs the station for time that passed before the game was opened.
    pub fn catch_up_from_before(&self, elapsed: Duration) {
        self.pass(&mut self.lock(), elapsed);
    }

    /// While the game runs, the station is caught up at least every minute or so, even in the
    /// background. A longer time means that the game was closed, the computer asleep or the station on its way
    /// from another device.
    fn pass(&self, station: &mut Station, elapsed: Duration) {
        if let Some(new) = station.advance_through_absence(elapsed) {
            // It is told in the greeting, and nothing of it makes a sound.
            station.take_events();
            let mut absence = lock(&self.absence);
            *absence = Some(match absence.take() {
                Some(unseen) => unseen.and(new),
                None => new,
            });
        }
    }

    /// What the player hasn't been told yet about time they were away.
    pub fn absence(&self) -> Option<Absence> {
        lock(&self.absence).clone()
    }

    pub fn dismiss_absence(&self) {
        *lock(&self.absence) = None;
    }

    /// Puts another station in this one's place. The only time before now that it lives through is
    /// since it was left, if it was, which is given as the time since the start of 1970.
    pub fn replace(&self, new: Station, left_at: Option<Duration>) {
        let mut station = self.lock();
        let now = self.stopwatch.lap().ended.calendar;
        *station = new;
        self.dismiss_absence();
        if let Some(left_at) = left_at {
            // The two devices' clocks may differ.
            self.pass(&mut station, now.saturating_sub(left_at));
        }
    }
}
