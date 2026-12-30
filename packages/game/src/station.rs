//! The station itself. Each rule lives beside the part of the station it concerns.

use std::{collections::BTreeMap, time::Duration};

use crate::{
    reactor::Reactor,
    service::{Service, ServiceState},
    tuning,
};

/// One space station.
#[derive(Clone, Debug)]
pub struct Station {
    pub(crate) name: String,
    pub(crate) reactor: Reactor,
    pub(crate) headcount: u64,
    pub(crate) materials: f64,
    /// Only the services offered so far.
    pub(crate) services: BTreeMap<Service, ServiceState>,
    /// Time that has passed but doesn't yet fill a whole step.
    pub(crate) pending_time: Duration,
}

impl Station {
    /// A station that has just woken: nearly dark, with nothing online.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            reactor: Reactor::new(),
            headcount: tuning::STARTING_CREW,
            materials: tuning::STARTING_MATERIALS,
            services: BTreeMap::from([(Service::Fabrication, ServiceState::Offered)]),
            pending_time: Duration::ZERO,
        }
    }

    /// The same station with a different stockpile. It lets tests reach amounts that would take
    /// too long to play to, and is not for the game itself.
    #[doc(hidden)]
    pub fn with_materials(self, materials: f64) -> Self {
        Self { materials, ..self }
    }
}
