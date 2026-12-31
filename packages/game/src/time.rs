//! How time passes for the station.

use std::time::Duration;

use crate::{station::Station, tuning};

/// How much time passed between two moments, measured both with a timer and by the calendar. Many
/// computers stop the timer while they sleep, so a calendar that is well ahead is believed, even
/// though the player may have put it forward. Otherwise the timer is, because it never goes back.
pub fn time_passed(by_timer: Duration, by_calendar: Duration) -> Duration {
    if by_calendar > by_timer + tuning::CLOCKS_AGREE_WITHIN {
        by_calendar
    } else {
        by_timer
    }
}

impl Station {
    /// Runs the station for `elapsed` more time. Any amount is allowed, and the result doesn't
    /// depend on how the time is divided between calls.
    pub fn advance(&mut self, elapsed: Duration) {
        self.pending_time += elapsed;
        while self.pending_time >= tuning::TIME_STEP {
            if self.pending_time >= tuning::CUT_SHORT_FROM && self.only_makes_materials() {
                self.make_materials_for_pending_steps();
                break;
            }
            self.pending_time -= tuning::TIME_STEP;
            self.step();
        }
    }

    /// Whether time changes nothing but the stockpile, so that every step from here on is the same.
    /// Nothing in a step may depend on how large the stockpile is, or this would be wrong.
    fn only_makes_materials(&self) -> bool {
        let mut next = self.clone();
        next.step();
        next.materials = self.materials;
        next == *self
    }

    /// Runs all the steps there is time for at once. It gives what running each would, but for
    /// rounding.
    fn make_materials_for_pending_steps(&mut self) {
        let step = tuning::TIME_STEP.as_nanos();
        let pending = self.pending_time.as_nanos();
        self.make_materials((pending / step) as f64);
        self.pending_time = Duration::from_nanos((pending % step) as u64);
    }

    /// Everything that happens in one `TIME_STEP`.
    fn step(&mut self) {
        self.move_reactor_output();
        self.make_materials(1.0);
        self.receive_crew();
        self.notice_shortages();
        self.notice_milestones();
        self.offer_automation();
    }
}
