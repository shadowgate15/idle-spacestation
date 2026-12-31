use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use game::{Absence, Station};

use crate::clock::Clock;

/// The station being played, and the clock that says how much time it has yet to live through.
/// The interface and saving share it, and saving may happen on a thread of its own.
pub struct LiveStation {
    station: Mutex<Station>,
    /// What the station did while the player was away, until they have seen it.
    absence: Mutex<Option<Absence>>,
    clock: Arc<dyn Clock>,
}

impl LiveStation {
    pub fn new(station: Station, clock: Arc<dyn Clock>) -> Self {
        Self {
            station: Mutex::new(station),
            absence: Mutex::new(None),
            clock,
        }
    }

    /// The station as it was last caught up. Don't hold it for longer than one use.
    pub fn lock(&self) -> MutexGuard<'_, Station> {
        self.station.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs the station for the time that has passed since this was last called.
    pub fn catch_up(&self) {
        // The time is taken with the station locked, so that it can't go to a replacement.
        let mut station = self.lock();
        self.pass(&mut station, self.clock.take_elapsed());
    }

    /// Runs the station for time that passed before the game was opened.
    pub fn catch_up_from_before(&self, elapsed: Duration) {
        self.pass(&mut self.lock(), elapsed);
    }

    /// While the game runs, the station is caught up at least every minute or so, even in the
    /// background. A longer time means that the game was closed or the computer asleep.
    fn pass(&self, station: &mut Station, elapsed: Duration) {
        if let Some(new) = station.advance_through_absence(elapsed) {
            // It is told in the greeting, and nothing of it makes a sound.
            station.take_events();
            let mut absence = self.lock_absence();
            *absence = Some(match absence.take() {
                Some(unseen) => unseen.and(new),
                None => new,
            });
        }
    }

    /// What the player hasn't been told yet about time they were away.
    pub fn absence(&self) -> Option<Absence> {
        self.lock_absence().clone()
    }

    pub fn dismiss_absence(&self) {
        *self.lock_absence() = None;
    }

    fn lock_absence(&self) -> MutexGuard<'_, Option<Absence>> {
        self.absence.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts another station in this one's place. Time that has already passed isn't its own.
    pub fn replace(&self, new: Station) {
        let mut station = self.lock();
        self.clock.take_elapsed();
        *station = new;
        self.dismiss_absence();
    }
}
