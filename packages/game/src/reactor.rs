//! The source of the station's power.

use serde::{Deserialize, Serialize};

use crate::{
    cooling::ReactorCooling,
    station::Station,
    tuning,
    upgrade::{Part, UpgradeView},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reactor {
    pub(crate) level: u64,
    /// In kW.
    pub(crate) output: f64,
}

impl Reactor {
    pub(crate) fn new() -> Self {
        Self {
            level: tuning::STARTING_LEVEL,
            output: tuning::reactor_minimum_output(tuning::STARTING_LEVEL),
        }
    }
}

/// What the player can know about the reactor. Power is in kW.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactorView {
    pub level: u64,
    pub output: f64,
    pub capacity: f64,
    pub cooling: ReactorCooling,
    pub upgrade: UpgradeView,
}

impl Station {
    /// The output the reactor is moving toward, in kW. It is never below the minimum, so a
    /// shortage can't stop the station from recovering.
    pub(crate) fn reactor_target(&self) -> f64 {
        let level = self.reactor.level;
        (tuning::reactor_minimum_output(level) + self.cooling_provided())
            .min(tuning::reactor_capacity(level))
    }

    /// Moves the reactor's output toward its target for one time step.
    pub(crate) fn move_reactor_output(&mut self) {
        let target = self.reactor_target();
        let remaining = target - self.reactor.output;
        // Closing a share of the gap never quite arrives, so the last of it is closed at once.
        if remaining.abs() <= target * tuning::OUTPUT_SETTLED_WITHIN {
            self.reactor.output = target;
        } else {
            self.reactor.output += remaining * tuning::OUTPUT_CHANGE_PER_STEP;
        }
    }

    /// Where the output ends up if nothing else changes. More output can power cooling better, which
    /// allows more output still, so it takes several rounds to find.
    pub(crate) fn settled_reactor_output(mut self) -> f64 {
        /// Enough for all but the slowest climbs, which end close to where they were going.
        const MOST_ROUNDS: u32 = 100;

        for _ in 0..MOST_ROUNDS {
            let target = self.reactor_target();
            let remaining = target - self.reactor.output;
            self.reactor.output = target;
            if remaining.abs() <= target * tuning::OUTPUT_SETTLED_WITHIN {
                break;
            }
        }
        self.reactor.output
    }

    pub(crate) fn reactor_view(&self) -> ReactorView {
        ReactorView {
            level: self.reactor.level,
            output: self.reactor.output,
            capacity: tuning::reactor_capacity(self.reactor.level),
            cooling: self.reactor_cooling(),
            upgrade: self
                .upgrade_view(Part::Reactor, self.reactor.level)
                .expect("the reactor can be upgraded"),
        }
    }
}
