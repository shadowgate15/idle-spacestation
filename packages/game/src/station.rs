//! The station itself. Each rule lives beside the part of the station it concerns.

use std::{collections::BTreeMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    automation::Automation,
    construction::Construction,
    launch::Run,
    log::Log,
    reactor::Reactor,
    service::{Service, ServiceState},
    shortage::{Shortage, ShortageWatch},
    tuning,
};

/// One space station. Its fields, and those of the types inside it, are what a save holds: see
/// `save.rs` before changing them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Station {
    pub(crate) name: String,
    pub(crate) reactor: Reactor,
    pub(crate) headcount: u64,
    /// How much longer the next crew take to arrive, not counting time without room.
    pub(crate) next_arrival_in: Duration,
    pub(crate) materials: f64,
    /// Only the services offered so far.
    pub(crate) services: BTreeMap<Service, ServiceState>,
    #[serde(default)]
    pub(crate) automation: Automation,
    /// A save from before there was any construction holds none.
    #[serde(default)]
    pub(crate) construction: Construction,
    /// `None` when the station is from a save that didn't hold it.
    #[serde(default)]
    pub(crate) run: Option<Run>,
    /// Time that has passed but doesn't yet fill a whole step.
    pub(crate) pending_time: Duration,
    /// What the log has said about each shortage. One that isn't here has never been noticed.
    pub(crate) shortages: BTreeMap<Shortage, ShortageWatch>,
    pub(crate) log: Log,
}

impl Station {
    /// A station that has just woken: nearly dark, with nothing online.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            reactor: Reactor::new(),
            headcount: tuning::STARTING_CREW,
            next_arrival_in: tuning::ARRIVAL_INTERVAL,
            materials: tuning::STARTING_MATERIALS,
            services: BTreeMap::from([(Service::Fabrication, ServiceState::Offered)]),
            automation: Automation::default(),
            construction: Construction::default(),
            run: Some(Run::default()),
            pending_time: Duration::ZERO,
            shortages: BTreeMap::new(),
            log: Log::new(),
        }
    }
}
