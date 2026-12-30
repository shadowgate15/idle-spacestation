//! Turning a station into text to be stored, and back.

use std::{collections::BTreeSet, error::Error, fmt};

use serde::{Deserialize, Serialize};

use crate::{
    log::Log,
    reactor::Reactor,
    service::{OnlineService, Service, ServiceState},
    shortage::ShortageWatch,
    station::Station,
    tuning,
};

/// Which saves this build can read. Raise it whenever a save written by an earlier build no longer
/// loads, so that the player is told the save is from another version and not that it is damaged.
const VERSION: u64 = 4;

/// Levels and headcount rise one at a time, so play never gets near this. Up to here they are
/// exact as `f64`, and arithmetic on them can't overflow.
const HIGHEST_COUNT: u64 = 1 << f64::MANTISSA_DIGITS;

/// The part of a save that every version can read.
#[derive(Deserialize)]
struct Header {
    version: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save<S> {
    version: u64,
    station: S,
}

/// Why a station can't be resumed from a save. Displays as the station telling the player that
/// it has started over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// It isn't a whole save, or it describes a station that can't exist.
    Unreadable,
    /// It is from a version of the game that this one can't read.
    Incompatible,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LoadError::Unreadable => {
                "My save is damaged and I can't read it. I have started over as a new station."
            }
            LoadError::Incompatible => {
                "My save is from another version of me. I have started over as a new station."
            }
        })
    }
}

impl Error for LoadError {}

impl Station {
    /// Everything needed to resume this station later, as text to be stored as it is.
    pub fn save(&self) -> String {
        serde_json::to_string(&Save {
            version: VERSION,
            station: self,
        })
        .expect("a station can always be written")
    }

    /// The station that `save` wrote as `text`.
    pub fn load(text: &str) -> Result<Self, LoadError> {
        let header: Header = serde_json::from_str(text).map_err(|_| LoadError::Unreadable)?;
        if header.version != VERSION {
            return Err(LoadError::Incompatible);
        }
        let save: Save<Self> = serde_json::from_str(text).map_err(|_| LoadError::Unreadable)?;
        if save.station.is_possible() {
            Ok(save.station)
        } else {
            Err(LoadError::Unreadable)
        }
    }
}

// Whether what was read is something play can lead to, since a save can be damaged or edited.
// The rules rely on these limits. Each check names every field, without `..`, so that a new one
// doesn't compile until its limits have been considered here.

impl Station {
    fn is_possible(&self) -> bool {
        let Self {
            // No rule depends on it, so any text will do.
            name: _,
            reactor,
            headcount,
            next_arrival_in,
            materials,
            services,
            pending_time,
            shortages,
            log,
        } = self;

        let crew_at_work = services
            .values()
            .try_fold(0_u64, |total, state| total.checked_add(state.crew()));

        reactor.is_possible()
            // Nobody dies or leaves.
            && (tuning::STARTING_CREW..=HIGHEST_COUNT).contains(headcount)
            && *next_arrival_in <= tuning::ARRIVAL_INTERVAL
            && crew_at_work.is_some_and(|at_work| at_work <= *headcount)
            && (0.0..=f64::MAX).contains(materials)
            && services.contains_key(&Service::Fabrication)
            && services.iter().all(|(&service, state)| {
                state.is_possible(service)
                    && offered_after(service).is_none_or(|earlier| services.contains_key(&earlier))
            })
            && *pending_time < tuning::TIME_STEP
            && shortages.values().all(ShortageWatch::is_possible)
            && log.is_possible()
    }
}

impl ShortageWatch {
    fn is_possible(&self) -> bool {
        let Self {
            is_noticed: _,
            changed_for,
        } = self;
        *changed_for < tuning::SHORTAGE_NOTICED_AFTER
    }
}

impl Log {
    fn is_possible(&self) -> bool {
        let Self { events } = self;
        // Each event has only one line, which also limits how long the log can be.
        events.iter().collect::<BTreeSet<_>>().len() == events.len()
    }
}

impl Reactor {
    fn is_possible(&self) -> bool {
        /// Growth is worked out with `powf`, whose last digits can differ between systems, so a
        /// save from elsewhere may be this fraction outside the limits.
        const TOLERANCE: f64 = 1e-9;

        let Self { level, output } = self;
        is_possible_level(*level) && {
            // Output takes time to reach the minimum of a new level, and several levels can be
            // bought at once, so only the first level's minimum is certain.
            let minimum =
                tuning::reactor_minimum_output(tuning::STARTING_LEVEL) * (1.0 - TOLERANCE);
            let capacity = tuning::reactor_capacity(*level) * (1.0 + TOLERANCE);
            (minimum..=capacity).contains(output)
        }
    }
}

impl ServiceState {
    fn is_possible(&self, service: Service) -> bool {
        match self {
            Self::Offered => true,
            Self::Online(OnlineService {
                level,
                crew,
                // Only a limit the player can choose can be read.
                power_limit: _,
            }) => is_possible_level(*level) && *crew <= tuning::crew_needed(service, *level),
        }
    }

    fn crew(&self) -> u64 {
        match self {
            Self::Offered => 0,
            Self::Online(online) => online.crew,
        }
    }
}

fn is_possible_level(level: u64) -> bool {
    (tuning::STARTING_LEVEL..=HIGHEST_COUNT).contains(&level)
}

/// The service that is always offered before this one.
fn offered_after(service: Service) -> Option<Service> {
    match service {
        Service::Fabrication => None,
        Service::Cooling => Some(Service::Fabrication),
        Service::LifeSupport => Some(Service::Cooling),
    }
}
