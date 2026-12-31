//! Repeatable improvements to one part of the station, paid for from its stockpile.

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal, log::Event, materials::ResourceAmount, service::Service, station::Station,
    tuning,
};

/// A part of the station that has a level. All of them can be upgraded except construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Part {
    Reactor,
    Service(Service),
}

/// What the player can know about a part's next upgrade.
#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeView {
    pub cost: Vec<ResourceAmount>,
    /// What the station still lacks of the cost. It is empty when the upgrade is affordable.
    pub missing: Vec<ResourceAmount>,
    pub gain: Gain,
    pub added_needs: AddedNeeds,
}

/// How much more an upgraded part can do when it runs fully.
#[derive(Clone, Debug, PartialEq)]
pub enum Gain {
    /// In kW.
    Reactor {
        capacity: f64,
        minimum_output: f64,
        /// How much more it would give now, with cooling as it is. It is less than the capacity when
        /// cooling can't keep up.
        usable: f64,
    },
    /// Materials made each second.
    Fabrication {
        rate: f64,
    },
    /// The reactor output it allows above the minimum, in kW.
    Cooling {
        capacity: f64,
    },
    LifeSupport {
        room: f64,
    },
}

/// How much more an upgraded part needs to run fully.
#[derive(Clone, Debug, PartialEq)]
pub struct AddedNeeds {
    /// In kW.
    pub power: f64,
    /// Headcount.
    pub crew: u64,
    /// The heat cooling must clear, in kW of reactor output.
    pub cooling: f64,
}

impl Station {
    pub(crate) fn upgrade(&mut self, part: Part) -> Result<(), Refusal> {
        let level = *self.level_mut(part)?;
        if level >= tuning::HIGHEST_COUNT {
            return Err(Refusal::HighestLevel);
        }
        let cost = tuning::upgrade_cost(part, level).ok_or(Refusal::NotUpgradable)?;
        self.spend(&cost)?;
        *self.level_mut(part)? += 1;
        self.log.record(Event::Upgraded(part));
        Ok(())
    }

    /// The level of the reactor or a running service, or `None` for a service that is offline or has
    /// no work to do, as construction has none between stages.
    pub(crate) fn level(&self, part: Part) -> Option<u64> {
        match part {
            Part::Reactor => Some(self.reactor.level),
            Part::Service(service) => self.running_service(service).map(|running| running.level),
        }
    }

    /// How many upgrades the player has bought, which the levels add up to.
    pub(crate) fn upgrades_bought(&self) -> u64 {
        let services = Service::KEEPING_STATION_GOING.map(Part::Service);
        services
            .into_iter()
            .chain([Part::Reactor])
            .filter_map(|part| self.level(part))
            .map(|level| level - tuning::STARTING_LEVEL)
            .sum()
    }

    fn level_mut(&mut self, part: Part) -> Result<&mut u64, Refusal> {
        match part {
            Part::Reactor => Ok(&mut self.reactor.level),
            Part::Service(service) => Ok(&mut self.online_service_mut(service)?.level),
        }
    }

    /// The upgrade that takes a part on from `level`, or `None` for one that can't be upgraded.
    pub(crate) fn upgrade_view(&self, part: Part, level: u64) -> Option<UpgradeView> {
        let cost = tuning::upgrade_cost(part, level)?;
        Some(UpgradeView {
            missing: self.missing(&cost),
            cost,
            gain: self.gain(part, level)?,
            added_needs: added_needs(part, level),
        })
    }

    fn gain(&self, part: Part, level: u64) -> Option<Gain> {
        let added = |amount: fn(u64) -> f64| amount(level + 1) - amount(level);
        Some(match part {
            Part::Reactor => Gain::Reactor {
                capacity: added(tuning::reactor_capacity),
                minimum_output: added(tuning::reactor_minimum_output),
                usable: self.usable_reactor_upgrade(),
            },
            Part::Service(Service::Fabrication) => Gain::Fabrication {
                rate: added(tuning::fabrication_rate),
            },
            Part::Service(Service::Cooling) => Gain::Cooling {
                capacity: added(tuning::cooling_capacity),
            },
            Part::Service(Service::LifeSupport) => Gain::LifeSupport {
                room: added(tuning::life_support_room),
            },
            Part::Service(Service::Construction) => return None,
        })
    }
}

fn added_needs(part: Part, level: u64) -> AddedNeeds {
    match part {
        Part::Reactor => {
            let heat =
                |level| tuning::reactor_capacity(level) - tuning::reactor_minimum_output(level);
            AddedNeeds {
                power: 0.0,
                crew: 0,
                cooling: heat(level + 1) - heat(level),
            }
        }
        Part::Service(service) => AddedNeeds {
            power: tuning::power_needed(service, level + 1) - tuning::power_needed(service, level),
            crew: tuning::crew_needed(service, level + 1) - tuning::crew_needed(service, level),
            cooling: 0.0,
        },
    }
}
