//! Noticing when the whole station runs short of something, and when it no longer does.
//!
//! Only the log depends on this. To keep it calm, a shortage must be noticeable to start and
//! completely over to clear, and either must last a while before the station remarks on it.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{log::Event, station::Station, tuning};

/// Something there can be too little of for the station as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Shortage {
    Power,
    Crew,
    Room,
}

impl Shortage {
    const ALL: [Self; 3] = [Self::Power, Self::Crew, Self::Room];
}

/// What the station has noticed about one kind of shortage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShortageWatch {
    /// Whether the last thing the station noticed was the shortage starting.
    pub(crate) is_noticed: bool,
    /// How long the opposite has been true.
    pub(crate) changed_for: Duration,
}

impl Station {
    /// Watches for shortages starting and clearing during one time step.
    pub(crate) fn notice_shortages(&mut self) {
        for shortage in Shortage::ALL {
            let met = self.share_met(shortage);
            let watch = self.shortages.entry(shortage).or_default();
            let has_changed = if watch.is_noticed {
                met >= 1.0
            } else {
                met < tuning::SHORTAGE_NOTICED_BELOW
            };
            if !has_changed {
                watch.changed_for = Duration::ZERO;
                continue;
            }
            watch.changed_for += tuning::TIME_STEP;
            if watch.changed_for >= tuning::SHORTAGE_NOTICED_AFTER {
                watch.changed_for = Duration::ZERO;
                watch.is_noticed = !watch.is_noticed;
                self.log.record(if watch.is_noticed {
                    Event::ShortageStarted(shortage)
                } else {
                    Event::ShortageCleared(shortage)
                });
            }
        }
    }

    /// How much of what the station wants it has. It is 1 or more when there is enough.
    fn share_met(&self, shortage: Shortage) -> f64 {
        match shortage {
            Shortage::Power => self.power_share(),
            Shortage::Crew => match self.crew_needed() {
                0 => 1.0,
                needed => self.headcount as f64 / needed as f64,
            },
            Shortage::Room => self.crew_effectiveness(),
        }
    }
}
