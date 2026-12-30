//! Turning a station into text to be stored, and back.

use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

use crate::{
    reactor::Reactor,
    service::{OnlineService, Service, ServiceState},
    station::Station,
    tuning,
};

/// Which saves this build can read. Raise it whenever a save written by an earlier build no longer
/// loads, so that the player is told the save is from another version and not that it is damaged.
const VERSION: u64 = 1;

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
            name: _,
            reactor,
            headcount,
            materials,
            services,
            pending_time,
        } = self;

        let crew_at_work = services
            .values()
            .try_fold(0_u64, |total, state| total.checked_add(state.crew()));

        reactor.is_possible()
            // Nobody dies or leaves.
            && *headcount >= tuning::STARTING_CREW
            && crew_at_work.is_some_and(|at_work| at_work <= *headcount)
            && (0.0..=f64::MAX).contains(materials)
            && services.contains_key(&Service::Fabrication)
            && services.iter().all(|(&service, state)| {
                state.is_possible(service)
                    && offered_after(service).is_none_or(|earlier| services.contains_key(&earlier))
            })
            && *pending_time < tuning::TIME_STEP
    }
}

impl Reactor {
    fn is_possible(&self) -> bool {
        let Self { output } = self;
        (tuning::REACTOR_MINIMUM_OUTPUT..=tuning::REACTOR_CAPACITY).contains(output)
    }
}

impl ServiceState {
    fn is_possible(&self, service: Service) -> bool {
        match self {
            Self::Offered => true,
            Self::Online(OnlineService { crew }) => *crew <= tuning::crew_needed(service),
        }
    }

    fn crew(&self) -> u64 {
        match self {
            Self::Offered => 0,
            Self::Online(online) => online.crew,
        }
    }
}

/// The service that is always offered before this one.
fn offered_after(service: Service) -> Option<Service> {
    match service {
        Service::Fabrication => None,
        Service::Cooling => Some(Service::Fabrication),
        Service::LifeSupport => Some(Service::Cooling),
    }
}
