//! Every starting value, rate and threshold, so the game can be tuned in one place.
//!
//! Power is in kW, rates are per second, and thresholds are fractions.

use std::time::Duration;

use crate::service::Service;

/// Time advances in steps of this length. Shorter steps are smoother but cost more.
pub(crate) const TIME_STEP: Duration = Duration::from_millis(100);

/// A longer gap between two measurements of time means the computer was asleep.
pub(crate) const LONGEST_AWAKE_GAP: Duration = Duration::from_secs(120);

pub(crate) const STARTING_CREW: u64 = 2;
pub(crate) const STARTING_MATERIALS: f64 = 5.0;

/// What the reactor gives without any cooling.
pub(crate) const REACTOR_MINIMUM_OUTPUT: f64 = 4.0;
pub(crate) const REACTOR_CAPACITY: f64 = 10.0;

/// The power a service needs to run fully.
pub(crate) const fn power_needed(service: Service) -> f64 {
    match service {
        Service::Fabrication => 3.0,
        Service::Cooling => 3.0,
        Service::LifeSupport => 2.0,
    }
}

/// The crew a service needs to run fully.
pub(crate) const fn crew_needed(service: Service) -> u64 {
    match service {
        Service::Fabrication => 2,
        Service::Cooling => 1,
        Service::LifeSupport => 1,
    }
}

/// Materials made each second when fabrication runs fully.
pub(crate) const FABRICATION_RATE: f64 = 0.5;

/// The lowest efficiency at which a service is strained rather than badly short.
pub(crate) const STRAINED_FROM: f64 = 0.5;
