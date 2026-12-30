use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use game::Station;

use crate::clock::Clock;

/// The station being played, and the clock that says how much time it has yet to live through.
/// The interface and saving share it, and saving may happen on a thread of its own.
pub struct LiveStation {
    station: Mutex<Station>,
    clock: Arc<dyn Clock>,
}

impl LiveStation {
    pub fn new(station: Station, clock: Arc<dyn Clock>) -> Self {
        Self {
            station: Mutex::new(station),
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
        station.advance(self.clock.take_elapsed());
    }

    /// Puts another station in this one's place. Time that has already passed isn't its own.
    pub fn replace(&self, new: Station) {
        let mut station = self.lock();
        self.clock.take_elapsed();
        *station = new;
    }
}
