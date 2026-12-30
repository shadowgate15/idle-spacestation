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
    pub(crate) power: f64,
    pub(crate) crew: f64,
}

impl NeedsMet {
    pub(crate) fn efficiency(&self) -> f64 {
        self.power.min(self.crew)
    }

    /// The worst-met need, or both when they are about equally short. It is `None` when every
    /// need is met.
    pub(crate) fn cause(&self) -> Option<Cause> {
        let worst = self.efficiency();
        let to_blame = |met: f64| met < 1.0 && met - worst <= tuning::EQUALLY_SHORT_WITHIN;
        match (to_blame(self.power), to_blame(self.crew)) {
            (false, false) => None,
            (true, false) => Some(Cause::Power),
            (false, true) => Some(Cause::Crew),
            (true, true) => Some(Cause::PowerAndCrew),
        }
    }

    pub(crate) fn status(&self) -> Status {
        Status::at(self.efficiency())
    }
}
