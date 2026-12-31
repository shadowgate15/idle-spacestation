//! What the hum says about the station.

use game::{Service, ServiceCondition, View};
use serde::Serialize;

/// How many upgrades make the hum half as full as it can get.
const HALF_FULL_AFTER: f64 = 10.0;

/// How the hum should sound, as `engine.js` takes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Hum {
    /// From 0 for a station without upgrades towards 1.
    fullness: f64,
    voices: Voices,
}

/// How well each part is doing, from 0 to 1, or `None` when it is offline and so silent.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Voices {
    /// The reactor isn't a service and has no efficiency. It falls short when more power is wanted
    /// from it than it gives.
    reactor: Option<f64>,
    fabrication: Option<f64>,
    cooling: Option<f64>,
    life_support: Option<f64>,
}

impl Hum {
    pub fn of(view: &View) -> Self {
        let online = |service| match &view.service(service)?.condition {
            ServiceCondition::Offered => None,
            ServiceCondition::Online(operation) => Some(operation),
        };
        let efficiency = |service| Some(rounded(online(service)?.efficiency));
        let power = &view.power;
        let power_met = if power.shortfall > 0.0 {
            power.generated / power.wanted
        } else {
            1.0
        };

        let levels = [Service::Fabrication, Service::Cooling, Service::LifeSupport]
            .into_iter()
            .filter_map(|service| Some(online(service)?.level))
            .chain([view.reactor.level]);
        let upgrades: f64 = levels.map(|level| (level - 1) as f64).sum();

        Self {
            fullness: rounded(upgrades / (upgrades + HALF_FULL_AFTER)),
            voices: Voices {
                reactor: Some(rounded(power_met)),
                fabrication: efficiency(Service::Fabrication),
                cooling: efficiency(Service::Cooling),
                life_support: efficiency(Service::LifeSupport),
            },
        }
    }
}

/// Differences too small to hear aren't worth passing on.
fn rounded(share: f64) -> f64 {
    (share * 100.0).round() / 100.0
}
