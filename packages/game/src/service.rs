//! The station's services: which exist, and how each one stands.

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    efficiency::{Cause, NeedsMet, Status},
    station::Station,
    tuning,
};

/// A station function that consumes power and crew to provide something the station needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Service {
    Fabrication,
    Cooling,
    LifeSupport,
}

impl Service {
    pub const fn name(self) -> &'static str {
        match self {
            Service::Fabrication => "Fabrication",
            Service::Cooling => "Cooling",
            Service::LifeSupport => "Life support",
        }
    }
}

/// A service the station has been offered. The station holds none for services it can't reach yet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) enum ServiceState {
    Offered,
    Online(OnlineService),
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OnlineService {
    /// The crew assigned to it.
    pub(crate) crew: u64,
}

/// What the player can know about a service they have been offered.
#[derive(Clone, Debug, PartialEq)]
pub struct ServiceView {
    pub service: Service,
    /// In kW, to run fully.
    pub power_needed: f64,
    /// Headcount, to run fully.
    pub crew_needed: u64,
    pub condition: ServiceCondition,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServiceCondition {
    /// Ready to be brought online.
    Offered,
    Online(Operation),
}

/// How an online service is running.
#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    /// The crew assigned to it.
    pub crew: u64,
    /// In kW.
    pub power_drawn: f64,
    /// From 0 to 1.
    pub efficiency: f64,
    /// The worst-met need, or `None` when every need is met.
    pub cause: Option<Cause>,
    pub status: Status,
}

impl Station {
    pub(crate) fn bring_online(&mut self, service: Service) -> Result<(), Refusal> {
        let state = self.services.get_mut(&service).ok_or(Refusal::NotOffered)?;
        match state {
            ServiceState::Offered => {
                *state = ServiceState::Online(OnlineService::default());
                Ok(())
            }
            ServiceState::Online(_) => Err(Refusal::AlreadyOnline),
        }
    }

    /// The services that are online, in the order they are offered.
    pub(crate) fn online_services(&self) -> impl Iterator<Item = (Service, &OnlineService)> {
        self.services
            .iter()
            .filter_map(|(&service, state)| match state {
                ServiceState::Offered => None,
                ServiceState::Online(online) => Some((service, online)),
            })
    }

    pub(crate) fn online_service_mut(
        &mut self,
        service: Service,
    ) -> Result<&mut OnlineService, Refusal> {
        match self.services.get_mut(&service) {
            None => Err(Refusal::NotOffered),
            Some(ServiceState::Offered) => Err(Refusal::NotOnline),
            Some(ServiceState::Online(online)) => Ok(online),
        }
    }

    pub(crate) fn service_views(&self) -> Vec<ServiceView> {
        self.services
            .iter()
            .map(|(&service, state)| ServiceView {
                service,
                power_needed: tuning::power_needed(service),
                crew_needed: tuning::crew_needed(service),
                condition: match state {
                    ServiceState::Offered => ServiceCondition::Offered,
                    ServiceState::Online(online) => {
                        ServiceCondition::Online(self.operation(service, online))
                    }
                },
            })
            .collect()
    }

    /// How fully a service runs, from 0 to 1. It is 0 for a service that isn't online.
    pub(crate) fn efficiency(&self, service: Service) -> f64 {
        match self.services.get(&service) {
            None | Some(ServiceState::Offered) => 0.0,
            Some(ServiceState::Online(online)) => self.needs_met(service, online).efficiency(),
        }
    }

    fn needs_met(&self, service: Service, online: &OnlineService) -> NeedsMet {
        NeedsMet {
            power: self.power_met(),
            crew: self.crew_met(service, online),
        }
    }

    fn operation(&self, service: Service, online: &OnlineService) -> Operation {
        let needs_met = self.needs_met(service, online);
        Operation {
            crew: online.crew,
            power_drawn: self.power_drawn(service),
            efficiency: needs_met.efficiency(),
            cause: needs_met.cause(),
            status: needs_met.status(),
        }
    }
}
