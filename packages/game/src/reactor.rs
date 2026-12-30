//! The source of the station's power.

use serde::{Deserialize, Serialize};

use crate::{
    station::Station,
    tuning,
    upgrade::{Part, UpgradeView},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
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

    /// The output is never below the minimum, so it rises at once with it.
    pub(crate) fn raise_level(&mut self) {
        self.level += 1;
        self.output = self.output.max(tuning::reactor_minimum_output(self.level));
    }
}

/// What the player can know about the reactor. Power is in kW.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactorView {
    pub level: u64,
    pub output: f64,
    pub capacity: f64,
    pub upgrade: UpgradeView,
}

impl Station {
    pub(crate) fn reactor_view(&self) -> ReactorView {
        ReactorView {
            level: self.reactor.level,
            output: self.reactor.output,
            capacity: tuning::reactor_capacity(self.reactor.level),
            upgrade: self.upgrade_view(Part::Reactor, self.reactor.level),
        }
    }
}
