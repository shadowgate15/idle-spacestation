//! How fully a service runs, and which of its needs is worst met.

use crate::tuning;

/// The need that holds a service back most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Power,
    Crew,
    PowerAndCrew,
}

/// How well a service is doing, for showing at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Healthy,
    Strained,
    BadlyShort,
}

/// How much of each need a service is getting, from 0 to 1.
pub(crate) struct NeedsMet {
    pub(crate) power: f64,
    pub(crate) crew: f64,
}

impl NeedsMet {
    pub(crate) fn efficiency(&self) -> f64 {
        self.power.min(self.crew)
    }

    /// The worst-met need, or `None` when every need is met.
    pub(crate) fn cause(&self) -> Option<Cause> {
        if self.efficiency() >= 1.0 {
            None
        } else if self.power < self.crew {
            Some(Cause::Power)
        } else if self.crew < self.power {
            Some(Cause::Crew)
        } else {
            Some(Cause::PowerAndCrew)
        }
    }

    pub(crate) fn status(&self) -> Status {
        let efficiency = self.efficiency();
        if efficiency >= 1.0 {
            Status::Healthy
        } else if efficiency >= tuning::STRAINED_FROM {
            Status::Strained
        } else {
            Status::BadlyShort
        }
    }
}
