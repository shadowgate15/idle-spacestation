//! How fully a service runs, and which of its needs is worst met.

use crate::tuning;

/// The need that holds a service back most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The station is short of power.
    Power,
    /// The player's own limit, which holds the service back more than any shortage of power does.
    PowerLimit,
    Crew,
    PowerAndCrew,
    PowerLimitAndCrew,
}

/// How well a service is doing, for showing at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Healthy,
    Strained,
    BadlyShort,
}

impl Status {
    pub(crate) fn at(efficiency: f64) -> Self {
        if efficiency >= 1.0 {
            Status::Healthy
        } else if efficiency >= tuning::STRAINED_FROM {
            Status::Strained
        } else {
            Status::BadlyShort
        }
    }
}

/// How much of each need a service is getting, from 0 to 1.
pub(crate) struct NeedsMet {
    /// The share it gets of the power it asks for.
    pub(crate) power_share: f64,
    /// The share of its need that the player's limit lets it ask for.
    pub(crate) power_limit: f64,
    pub(crate) crew: f64,
}

impl NeedsMet {
    pub(crate) fn efficiency(&self) -> f64 {
        self.power().min(self.crew)
    }

    fn power(&self) -> f64 {
        self.power_share * self.power_limit
    }

    /// The worst-met need, or both when they are about equally short. It is `None` when every
    /// need is met. Low power is blamed on whichever of the limit and the shortage is lower.
    pub(crate) fn cause(&self) -> Option<Cause> {
        let worst = self.efficiency();
        let to_blame = |met: f64| met < 1.0 && met - worst <= tuning::EQUALLY_SHORT_WITHIN;
        let limited = self.power_limit < self.power_share;
        match (to_blame(self.power()), to_blame(self.crew)) {
            (false, false) => None,
            (true, false) if limited => Some(Cause::PowerLimit),
            (true, false) => Some(Cause::Power),
            (false, true) => Some(Cause::Crew),
            (true, true) if limited => Some(Cause::PowerLimitAndCrew),
            (true, true) => Some(Cause::PowerAndCrew),
        }
    }

    pub(crate) fn status(&self) -> Status {
        Status::at(self.efficiency())
    }
}
