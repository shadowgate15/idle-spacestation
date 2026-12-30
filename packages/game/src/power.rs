//! The power services ask for, and how it is shared between them.

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    service::{OnlineService, Service},
    station::Station,
    tuning,
};

/// The most power a service may draw, as a share of what it needs to run fully. The player chooses
/// it in even steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct PowerLimit {
    percent: u8,
}

impl PowerLimit {
    /// A limit that holds nothing back.
    pub const FULL: Self = Self { percent: 100 };

    /// How far apart the limits a player can choose are, in percent.
    pub const STEP_PERCENT: u8 = tuning::POWER_LIMIT_STEP_PERCENT;

    /// The limit at `percent`, or `None` when that is over 100 or between two steps.
    pub fn from_percent(percent: u8) -> Option<Self> {
        let allowed = percent <= Self::FULL.percent && percent.is_multiple_of(Self::STEP_PERCENT);
        allowed.then_some(Self { percent })
    }

    pub fn percent(self) -> u8 {
        self.percent
    }

    /// From 0 to 1.
    pub fn fraction(self) -> f64 {
        f64::from(self.percent) / f64::from(Self::FULL.percent)
    }
}

impl TryFrom<u8> for PowerLimit {
    type Error = &'static str;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        Self::from_percent(percent).ok_or("not a power limit the player can choose")
    }
}

impl From<PowerLimit> for u8 {
    fn from(limit: PowerLimit) -> Self {
        limit.percent()
    }
}

/// What the player can know about power, in kW.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerView {
    pub generated: f64,
    /// What all online services ask for together, under their limits.
    pub wanted: f64,
    /// How much of what is wanted isn't generated. It is 0 when there is enough.
    pub shortfall: f64,
    /// How much of what is generated isn't wanted. It is 0 when there is none to spare.
    pub spare: f64,
}

impl Station {
    pub(crate) fn power_view(&self) -> PowerView {
        let generated = self.reactor.output;
        let wanted = self.power_wanted();
        PowerView {
            generated,
            wanted,
            shortfall: (wanted - generated).max(0.0),
            spare: (generated - wanted).max(0.0),
        }
    }

    pub(crate) fn limit_power(
        &mut self,
        service: Service,
        limit: PowerLimit,
    ) -> Result<(), Refusal> {
        self.online_service_mut(service)?.power_limit = limit;
        Ok(())
    }

    /// The power an online service draws, in kW. Being short on crew doesn't reduce it.
    pub(crate) fn power_drawn(&self, service: Service, online: &OnlineService) -> f64 {
        power_asked_for(service, online) * self.power_share()
    }

    /// How much of what each online service asks for it gets, from 0 to 1. It is the same for all.
    pub(crate) fn power_share(&self) -> f64 {
        let wanted = self.power_wanted();
        if wanted > self.reactor.output {
            self.reactor.output / wanted
        } else {
            1.0
        }
    }

    /// All the power that online services ask for under their limits, in kW.
    fn power_wanted(&self) -> f64 {
        self.online_services()
            .map(|(service, online)| power_asked_for(service, online))
            .sum()
    }

    /// All the power that online services need to run fully, in kW, whatever their limits.
    pub(crate) fn power_needed(&self) -> f64 {
        self.online_services()
            .map(|(service, online)| tuning::power_needed(service, online.level))
            .sum()
    }
}

fn power_asked_for(service: Service, online: &OnlineService) -> f64 {
    tuning::power_needed(service, online.level) * online.power_limit.fraction()
}
