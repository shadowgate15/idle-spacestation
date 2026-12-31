//! What cooling lets the reactor do.

use crate::{service::Service, station::Station, tuning};

/// How far cooling lets the reactor go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactorCooling {
    /// Cooling isn't online, so the reactor gives only its minimum output.
    Offline,
    /// Cooling is online but clears too little heat for the reactor to reach its capacity.
    HoldingBack,
    /// The reactor can reach its capacity.
    Enough,
}

impl Station {
    /// Whether the station needs more power than the reactor gives without cooling. Limits don't
    /// count: they hide the need rather than meet it.
    pub(crate) fn needs_cooling(&self) -> bool {
        self.power_needed() > tuning::reactor_minimum_output(self.reactor.level)
    }

    pub(crate) fn reactor_cooling(&self) -> ReactorCooling {
        if self.running_service(Service::Cooling).is_none() {
            ReactorCooling::Offline
        } else if self.reactor_target() < tuning::reactor_capacity(self.reactor.level) {
            ReactorCooling::HoldingBack
        } else {
            ReactorCooling::Enough
        }
    }

    /// How much more output the reactor's next upgrade would give with cooling's level and crew as
    /// they are, in kW.
    pub(crate) fn usable_reactor_upgrade(&self) -> f64 {
        let settled_at = |level| {
            let mut station = self.clone();
            station.reactor.level = level;
            station.settled_reactor_output()
        };
        let level = self.reactor.level;
        let added = tuning::reactor_capacity(level + 1) - tuning::reactor_capacity(level);
        (settled_at(level + 1) - settled_at(level)).min(added)
    }

    /// The reactor output that cooling allows above the minimum now, in kW.
    pub(crate) fn cooling_provided(&self) -> f64 {
        self.provided_by(Service::Cooling, tuning::cooling_capacity)
    }
}
