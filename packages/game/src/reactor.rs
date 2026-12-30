//! The source of the station's power.

use serde::{Deserialize, Serialize};

use crate::{station::Station, tuning};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reactor {
    /// In kW.
    pub(crate) output: f64,
}

impl Reactor {
    pub(crate) fn new() -> Self {
        Self {
            output: tuning::REACTOR_MINIMUM_OUTPUT,
        }
    }
}

/// What the player can know about the reactor, in kW.
#[derive(Clone, Debug, PartialEq)]
pub struct ReactorView {
    pub output: f64,
    pub capacity: f64,
}

impl Station {
    pub(crate) fn reactor_view(&self) -> ReactorView {
        ReactorView {
            output: self.reactor.output,
            capacity: tuning::REACTOR_CAPACITY,
        }
    }
}
