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
        if self.online_service(Service::Cooling).is_none() {
            ReactorCooling::Offline
        } else if self.reactor_target() < tuning::reactor_capacity(self.reactor.level) {
            ReactorCooling::HoldingBack
        } else {
            ReactorCooling::Enough
        }
    }

    /// The reactor output that cooling allows above the minimum now, in kW.
    pub(crate) fn cooling_provided(&self) -> f64 {
        self.online_service(Service::Cooling).map_or(0.0, |online| {
            tuning::cooling_capacity(online.level)
                * self.needs_met(Service::Cooling, online).efficiency()
        })
    }
}
