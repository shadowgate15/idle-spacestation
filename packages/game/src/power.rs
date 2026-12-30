//! The power services ask for, and how it is shared between them.

use crate::{
    service::{OnlineService, Service},
    station::Station,
    tuning,
};

/// What the player can know about power, in kW.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerView {
    /// What all online services ask for together.
    pub wanted: f64,
}

impl Station {
    pub(crate) fn power_view(&self) -> PowerView {
        PowerView {
            wanted: self.power_wanted(),
        }
    }

    /// The power an online service draws, in kW. Being short on crew doesn't reduce it.
    pub(crate) fn power_drawn(&self, service: Service, online: &OnlineService) -> f64 {
        tuning::power_needed(service, online.level) * self.power_met()
    }

    /// How much of an online service's need for power is met, from 0 to 1.
    pub(crate) fn power_met(&self) -> f64 {
        let wanted = self.power_wanted();
        if wanted > self.reactor.output {
            self.reactor.output / wanted
        } else {
            1.0
        }
    }

    fn power_wanted(&self) -> f64 {
        self.online_services()
            .map(|(service, online)| tuning::power_needed(service, online.level))
            .sum()
    }
}
