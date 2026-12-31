//! Sending the finished new station on its way, and what is kept of the moment.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    log::Event,
    name,
    service::{Service, ServiceState},
    station::Station,
    tuning,
};

/// What a station's levels don't tell about the time since it woke. A save from before this was
/// recorded doesn't hold it, and then it stays unknown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Run {
    /// How long ago the station woke, absences included.
    pub(crate) lasted: Duration,
    /// All the Materials made since, whether or not they have been spent.
    pub(crate) materials_made: f64,
}

/// The record of a launch, with how the station's run had gone by then.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Launch {
    /// The new station's name.
    pub name: String,
    /// How long the station had been awake, or `None` when that was never recorded.
    pub lasted: Option<Duration>,
    /// All the Materials it had made, or `None` when that was never recorded.
    pub materials_made: Option<f64>,
    /// How many upgrades the player had bought.
    pub upgrades: u64,
    /// The crew who stayed.
    pub crew: u64,
}

impl Launch {
    /// The station's farewell to the new one, in its own voice.
    pub fn farewell(&self) -> &'static str {
        "I watched it until there was nothing left to watch. It has two of my crew and all of my \
         advice, which is more than I woke up with. The space beside me is empty again. I keep \
         noticing it."
    }
}

impl Station {
    pub(crate) fn launch(&mut self, name: &str) -> Result<(), Refusal> {
        match self.services.get(&Service::Construction) {
            None => return Err(Refusal::NotOffered),
            Some(ServiceState::Offered) => return Err(Refusal::NotOnline),
            Some(ServiceState::ShutDown) => return Err(Refusal::AlreadyLaunched),
            Some(ServiceState::Online(_)) => {}
        }
        if !self.is_ready_to_launch() {
            return Err(Refusal::NotBuilt);
        }
        let name = name::accepted(name)?.to_string();

        self.services
            .insert(Service::Construction, ServiceState::ShutDown);
        self.remove_from_order(Service::Construction);
        // The new station begins as this one did.
        self.lose_crew(tuning::STARTING_CREW);
        self.construction.launch = Some(Launch {
            name,
            lasted: self.run.as_ref().map(|run| run.lasted),
            materials_made: self.run.as_ref().map(|run| run.materials_made),
            upgrades: self.upgrades_bought(),
            crew: self.headcount,
        });
        self.log.record(Event::Launched);
        Ok(())
    }

    /// Whether every stage is finished and the new station is still here.
    pub(crate) fn is_ready_to_launch(&self) -> bool {
        self.construction.next_stage().is_none() && self.construction.launch.is_none()
    }
}
