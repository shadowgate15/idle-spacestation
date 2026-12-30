//! The station itself. Each rule lives beside the part of the station it concerns.

use std::collections::BTreeMap;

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
        }
    }
}
