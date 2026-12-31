//! How time passes for the station.

use std::time::Duration;

use crate::{station::Station, tuning};

/// How much of the gap between two measurements of time counts. All of it does, unless it is so
/// long that the computer must have been asleep.
pub fn time_awake(gap: Duration) -> Duration {
    if gap > tuning::LONGEST_AWAKE_GAP {
        Duration::ZERO
    } else {
        gap
    }
}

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
        self.receive_crew();
        self.notice_shortages();
        self.notice_milestones();
        self.offer_automation();
    }
}
