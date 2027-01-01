//! How time passes for the station.

use std::time::Duration;

use crate::{follow_up::Happening, station::Station, tuning};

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
        if let Some(run) = &mut self.run {
            run.lasted = run.lasted.saturating_add(elapsed);
        }
        while self.pending_time >= tuning::TIME_STEP {
            if self.pending_time >= tuning::CUT_SHORT_FROM {
                let steps = self.pending_steps_alike();
                if steps > 0 {
                    self.run_alike(steps);
                    continue;
                }
            }
            self.pending_time -= tuning::TIME_STEP;
            self.step();
        }
    }

    /// How many of the steps there is time for would each change nothing but the stockpile and the
    /// progress of a stage, and those by the same amounts. Nothing in a step may depend on how large
    /// the stockpile is or how far a stage has come, until it is finished, or this would be wrong.
    fn pending_steps_alike(&self) -> u128 {
        let mut next = self.clone();
        next.step();
        next.materials = self.materials;
        next.run = self.run.clone();
        next.construction.worked = self.construction.worked;
        if next != *self {
            return 0;
        }
        let pending = self.pending_time.as_nanos() / tuning::TIME_STEP.as_nanos();
        self.steps_before_stage_finishes()
            .map_or(pending, |steps| steps.min(pending))
    }

    /// Runs this many steps at once. It gives what running each would, but for rounding the
    /// Materials.
    fn run_alike(&mut self, steps: u128) {
        self.make_materials(steps as f64);
        self.work_for_steps(steps);
        let passed = tuning::TIME_STEP.as_nanos() * steps;
        self.pending_time -= Duration::from_nanos_u128(passed);
    }

    /// Everything that happens in one `TIME_STEP`.
    fn step(&mut self) {
        self.move_reactor_output();
        self.make_materials(1.0);
        self.work_on_stage();
        self.receive_crew();
        self.notice_shortages();
        self.notice_milestones();
        self.follow_up(Happening::TimePassed);
    }
}
