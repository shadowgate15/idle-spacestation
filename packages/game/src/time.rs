//! How time passes for the station.

use std::time::Duration;

use crate::{station::Station, tuning};

impl Station {
    /// Runs the station for `elapsed` more time. Any amount is allowed, and the result doesn't
    /// depend on how the time is divided between calls.
    pub fn advance(&mut self, elapsed: Duration) {
        self.pending_time += elapsed;
        while self.pending_time >= tuning::TIME_STEP {
            self.pending_time -= tuning::TIME_STEP;
            self.step();
        }
    }

    /// Everything that happens in one `TIME_STEP`.
    fn step(&mut self) {
        self.move_reactor_output();
        self.make_materials();
    }
}
