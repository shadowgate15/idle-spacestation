//! The station's services: which exist, and how each one stands.

use std::{collections::btree_map::Entry, ops::Deref};

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    construction::Stage,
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
    LifeSupport,
    Cooling,
    Construction,
}

impl Service {
    /// Those that keep the station itself going, in the order they are offered. Construction comes
    /// after them. Services are declared, and so sorted, in this order too.
    pub(crate) const KEEPING_STATION_GOING: [Self; 3] =
        [Self::Fabrication, Self::LifeSupport, Self::Cooling];

    pub const fn name(self) -> &'static str {
        match self {
            Service::Fabrication => "Fabrication",
            Service::Cooling => "Cooling",
            Service::LifeSupport => "Life support",
            Service::Construction => "Construction",
        }
    }
}

/// A service the station has been offered. The station holds none for services it can't reach yet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) enum ServiceState {
    Offered,
    Online(OnlineService),
    /// Its work is done for good. Only construction ends this way, once it has launched what it built.
    ShutDown,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OnlineService {
    /// Construction stays at the first, because its stages set what it needs.
    pub(crate) level: u64,
    /// The crew assigned to it. Construction has none between stages.
    pub(crate) crew: u64,
    pub(crate) power_limit: PowerLimit,
}

/// An online service that has work to do, together with which one it is. Construction has none
/// between stages, and then it isn't running and no rule counts it.
#[derive(Clone, Copy)]
pub(crate) struct RunningService<'a> {
    pub(crate) service: Service,
    online: &'a OnlineService,
    /// What construction is building. Every other service has none.
    stage: Option<Stage>,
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
        match self.stage {
            Some(stage) => tuning::stage_power(stage),
            None => tuning::power_needed(self.service, self.level),
        }
    }

    /// Headcount, to run fully.
    pub(crate) fn crew_needed(self) -> u64 {
        match self.stage {
            Some(stage) => tuning::stage_crew(stage),
            None => tuning::crew_needed(self.service, self.level),
        }
    }
}

/// What the player can know about a service they have been offered.
#[derive(Clone, Debug, PartialEq)]
pub struct ServiceView {
    pub service: Service,
    /// In kW, to run fully. It is 0 while there is no work to do.
    pub power_needed: f64,
    /// Headcount, to run fully. It is 0 while there is no work to do.
    pub crew_needed: u64,
    pub condition: ServiceCondition,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServiceCondition {
    /// Ready to be brought online.
    Offered,
    Online(Operation),
    /// Online with no work to do, as construction is between stages. It needs nothing and draws
    /// nothing, and doesn't count towards balance.
    Waiting,
    /// Offline for good, as construction is after the launch.
    ShutDown,
}

/// How an online service with work to do is running.
#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    /// Construction stays at the first level.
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
    /// `None` for construction, which can't be upgraded.
    pub upgrade: Option<UpgradeView>,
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
                self.add_to_order(service);
                Ok(())
            }
            ServiceState::Online(_) => Err(Refusal::AlreadyOnline),
            ServiceState::ShutDown => Err(Refusal::AlreadyLaunched),
        }
    }

    pub(crate) fn is_online(&self, service: Service) -> bool {
        matches!(self.services.get(&service), Some(ServiceState::Online(_)))
    }

    /// Offers whichever of these comes next, once the station has a use for it. It is one at a time,
    /// so that the player meets life support before cooling is offered. Nothing takes an offer back.
    pub(crate) fn offer_life_support_or_cooling(&mut self) {
        if !self.services.contains_key(&Service::LifeSupport) {
            if self.is_short_of_crew() {
                self.offer(Service::LifeSupport);
            }
        } else if self.needs_cooling() {
            self.offer(Service::Cooling);
        }
    }

    /// Offers construction once enough crew are aboard to have some to spare for it. Nothing takes
    /// the offer back.
    pub(crate) fn offer_construction(&mut self) {
        if self.headcount >= tuning::CONSTRUCTION_OFFERED_FROM {
            self.offer(Service::Construction);
        }
    }

    fn offer(&mut self, service: Service) {
        if let Entry::Vacant(unoffered) = self.services.entry(service) {
            unoffered.insert(ServiceState::Offered);
            self.log.record(Event::Offered(service));
        }
    }

    /// The services that are online and have work to do, in the order they are offered.
    pub(crate) fn running_services(&self) -> impl Iterator<Item = RunningService<'_>> {
        self.services
            .iter()
            .filter_map(|(&service, state)| self.running(service, state))
    }

    /// The given service, or `None` when it isn't online or has no work to do.
    pub(crate) fn running_service(&self, service: Service) -> Option<RunningService<'_>> {
        self.running(service, self.services.get(&service)?)
    }

    fn running<'a>(&self, service: Service, state: &'a ServiceState) -> Option<RunningService<'a>> {
        let ServiceState::Online(online) = state else {
            return None;
        };
        let stage = match service {
            Service::Construction => Some(self.construction.stage_under_way()?),
            Service::Fabrication | Service::LifeSupport | Service::Cooling => None,
        };
        Some(RunningService {
            service,
            online,
            stage,
        })
    }

    pub(crate) fn online_service_mut(
        &mut self,
        service: Service,
    ) -> Result<&mut OnlineService, Refusal> {
        match self.services.get_mut(&service) {
            None => Err(Refusal::NotOffered),
            Some(ServiceState::Offered | ServiceState::ShutDown) => Err(Refusal::NotOnline),
            Some(ServiceState::Online(online)) => Ok(online),
        }
    }

    pub(crate) fn service_views(&self) -> Vec<ServiceView> {
        self.services
            .iter()
            .map(|(&service, state)| {
                let (power_needed, crew_needed, condition) = match self.running(service, state) {
                    Some(running) => (
                        running.power_needed(),
                        running.crew_needed(),
                        ServiceCondition::Online(self.operation(running)),
                    ),
                    None => (
                        tuning::power_needed(service, tuning::STARTING_LEVEL),
                        tuning::crew_needed(service, tuning::STARTING_LEVEL),
                        match state {
                            ServiceState::Offered => ServiceCondition::Offered,
                            ServiceState::Online(_) => ServiceCondition::Waiting,
                            ServiceState::ShutDown => ServiceCondition::ShutDown,
                        },
                    ),
                };
                ServiceView {
                    service,
                    power_needed,
                    crew_needed,
                    condition,
                }
            })
            .collect()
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
        self.running_service(service).map_or(0.0, |running| {
            at_level(running.level) * self.needs_met(running).efficiency()
        })
    }

    pub(crate) fn operation(&self, running: RunningService) -> Operation {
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
