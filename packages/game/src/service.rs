//! The station's services: which exist, and how each one stands.

use std::{collections::btree_map::Entry, ops::Deref};

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    efficiency::{Cause, NeedsMet, Status},
    log::Event,
    power::PowerLimit,
    station::Station,
    tuning,
    upgrade::{Part, UpgradeView},
};

/// A station function that consumes power and crew to provide something the station needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Service {
    Fabrication,
    Cooling,
    LifeSupport,
}

impl Service {
    /// In the order they are offered, which is also the order they are declared and so sorted in.
    pub(crate) const ALL: [Self; 3] = [Self::Fabrication, Self::Cooling, Self::LifeSupport];

    /// The service that is always offered before this one.
    pub(crate) fn offered_after(self) -> Option<Self> {
        Self::ALL.into_iter().rfind(|&earlier| earlier < self)
    }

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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OnlineService {
    pub(crate) level: u64,
    /// The crew assigned to it.
    pub(crate) crew: u64,
    pub(crate) power_limit: PowerLimit,
}

/// An online service together with which one it is.
#[derive(Clone, Copy)]
pub(crate) struct RunningService<'a> {
    pub(crate) service: Service,
    online: &'a OnlineService,
}

impl Deref for RunningService<'_> {
    type Target = OnlineService;

    fn deref(&self) -> &OnlineService {
        self.online
    }
}

impl RunningService<'_> {
    /// In kW, to run fully.
    pub(crate) fn power_needed(self) -> f64 {
        tuning::power_needed(self.service, self.level)
    }

    /// Headcount, to run fully.
    pub(crate) fn crew_needed(self) -> u64 {
        tuning::crew_needed(self.service, self.level)
    }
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
    pub level: u64,
    /// The crew assigned to it.
    pub crew: u64,
    pub power_limit: PowerLimit,
    /// In kW.
    pub power_drawn: f64,
    /// From 0 to 1.
    pub efficiency: f64,
    /// The worst-met need, or `None` when every need is met.
    pub cause: Option<Cause>,
    pub status: Status,
    pub upgrade: UpgradeView,
}

impl Station {
    pub(crate) fn bring_online(&mut self, service: Service) -> Result<(), Refusal> {
        let state = self.services.get_mut(&service).ok_or(Refusal::NotOffered)?;
        match state {
            ServiceState::Offered => {
                *state = ServiceState::Online(OnlineService {
                    level: tuning::STARTING_LEVEL,
                    crew: 0,
                    power_limit: PowerLimit::FULL,
                });
                self.log.record(Event::BroughtOnline(service));
                Ok(())
            }
            ServiceState::Online(_) => Err(Refusal::AlreadyOnline),
        }
    }

    /// Offers each service once the station has a use for it. Nothing takes an offer back.
    pub(crate) fn offer_services(&mut self) {
        if self.needs_cooling() {
            self.offer(Service::Cooling);
        }
        // Waiting until cooling is online keeps the two offers apart.
        if self.online_service(Service::Cooling).is_some() && self.is_short_of_crew() {
            self.offer(Service::LifeSupport);
        }
    }

    fn offer(&mut self, service: Service) {
        if let Entry::Vacant(unoffered) = self.services.entry(service) {
            unoffered.insert(ServiceState::Offered);
            self.log.record(Event::Offered(service));
        }
    }

    /// The services that are online, in the order they are offered.
    pub(crate) fn online_services(&self) -> impl Iterator<Item = RunningService<'_>> {
        self.services
            .iter()
            .filter_map(|(&service, state)| match state {
                ServiceState::Offered => None,
                ServiceState::Online(online) => Some(RunningService { service, online }),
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
            .map(|(&service, state)| {
                let (level, condition) = match state {
                    ServiceState::Offered => (tuning::STARTING_LEVEL, ServiceCondition::Offered),
                    ServiceState::Online(online) => (
                        online.level,
                        ServiceCondition::Online(
                            self.operation(RunningService { service, online }),
                        ),
                    ),
                };
                ServiceView {
                    service,
                    power_needed: tuning::power_needed(service, level),
                    crew_needed: tuning::crew_needed(service, level),
                    condition,
                }
            })
            .collect()
    }

    /// The given service, or `None` when it isn't online.
    pub(crate) fn online_service(&self, service: Service) -> Option<RunningService<'_>> {
        match self.services.get(&service) {
            None | Some(ServiceState::Offered) => None,
            Some(ServiceState::Online(online)) => Some(RunningService { service, online }),
        }
    }

    pub(crate) fn needs_met(&self, running: RunningService) -> NeedsMet {
        NeedsMet {
            power_share: self.power_share(),
            power_limit: running.power_limit.fraction(),
            crew_assigned: running.crew as f64 / running.crew_needed() as f64,
            crew_effectiveness: self.crew_effectiveness_at(running.service),
        }
    }

    /// How much a service provides now, given what it provides at each level when it runs fully.
    /// It is 0 when the service isn't online.
    pub(crate) fn provided_by(&self, service: Service, at_level: fn(u64) -> f64) -> f64 {
        self.online_service(service).map_or(0.0, |running| {
            at_level(running.level) * self.needs_met(running).efficiency()
        })
    }

    fn operation(&self, running: RunningService) -> Operation {
        let needs_met = self.needs_met(running);
        Operation {
            level: running.level,
            crew: running.crew,
            power_limit: running.power_limit,
            power_drawn: self.power_drawn(running),
            efficiency: needs_met.efficiency(),
            cause: needs_met.cause(),
            status: needs_met.status(),
            upgrade: self.upgrade_view(Part::Service(running.service), running.level),
        }
    }
}
