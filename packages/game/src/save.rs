//! Turning a station into text to be stored, and back.

use std::{collections::BTreeSet, error::Error, fmt, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    automation::{Automation, CrewPlacement},
    construction::{Construction, Stage},
    launch::{Launch, Run},
    log::{Event, Log},
    name,
    reactor::Reactor,
    service::{OnlineService, Service, ServiceState},
    shortage::ShortageWatch,
    station::Station,
    tuning,
};

/// Which saves this build can read. Raise it whenever a save written by an earlier build no longer
/// loads, so that the player is told the save is from another version and not that it is damaged.
const VERSION: u64 = 5;

/// The longest that any build has had crew take to arrive. A save may hold up to this, and loading
/// brings it down to what this build allows.
const LONGEST_ARRIVAL_INTERVAL: Duration = Duration::from_secs(30);

/// The part of a save that every version can read.
#[derive(Deserialize)]
struct Header {
    version: u64,
    #[serde(default)]
    saved_at: Option<Duration>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Save<S> {
    version: u64,
    /// The time since the start of 1970. Saves from before absences counted don't hold it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    saved_at: Option<Duration>,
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

/// When a save was written, as the time since the start of 1970, or `None` if it doesn't say.
pub fn saved_at(text: &str) -> Option<Duration> {
    serde_json::from_str::<Header>(text).ok()?.saved_at
}

impl Station {
    /// Everything needed to resume this station later, as text to be stored as it is.
    pub fn save(&self) -> String {
        self.write(None)
    }

    /// The same, with the time now, given as the time since the start of 1970. [`saved_at`] reads
    /// it back, to find how long the player was away.
    pub fn save_at(&self, now: Duration) -> String {
        self.write(Some(now))
    }

    fn write(&self, saved_at: Option<Duration>) -> String {
        serde_json::to_string(&Save {
            version: VERSION,
            saved_at,
            station: self,
        })
        .expect("a station can always be written")
    }

    /// The station that `save` wrote as `text`. One from an earlier build may also be offered a
    /// service, or automation, that it hadn't been yet, and be given a hint about launching.
    pub fn load(text: &str) -> Result<Self, LoadError> {
        let header: Header = serde_json::from_str(text).map_err(|_| LoadError::Unreadable)?;
        if header.version != VERSION {
            return Err(LoadError::Incompatible);
        }
        let save: Save<Self> = serde_json::from_str(text).map_err(|_| LoadError::Unreadable)?;
        let mut station = save.station;
        if !station.is_possible() {
            return Err(LoadError::Unreadable);
        }
        station.next_arrival_in = station.next_arrival_in.min(tuning::ARRIVAL_INTERVAL);
        // An earlier build may have saved it before giving a hint or making an offer that this one
        // would have. The hint comes first so that what it hints at isn't offered before it.
        station.hint_at_launching();
        station.offer_services();
        station.offer_automation();
        // The order was saved before construction had a place in it.
        if station.is_online(Service::Construction) {
            station.add_to_order(Service::Construction);
        }
        // The station can need its crew elsewhere if it was tuned differently then.
        station.place_crew();
        Ok(station)
    }
}

// Whether what was read is something play can lead to, since a save can be damaged or edited.
// The rules rely on these limits. Each check names every field, without `..`, so that a new one
// doesn't compile until its limits have been considered here.

impl Station {
    fn is_possible(&self) -> bool {
        let Self {
            name,
            reactor,
            headcount,
            next_arrival_in,
            materials,
            services,
            automation,
            construction,
            run,
            pending_time,
            shortages,
            log,
        } = self;

        let crew_at_work = services
            .values()
            .try_fold(0_u64, |total, state| total.checked_add(state.crew()));

        // Nobody dies, and nobody leaves but those who go with the new station.
        let fewest_crew = match construction.launch {
            Some(_) => 0,
            None => tuning::STARTING_CREW,
        };

        name::accepted(name) == Ok(name)
            && reactor.is_possible()
            && (fewest_crew..=tuning::HIGHEST_COUNT).contains(headcount)
            && *next_arrival_in <= LONGEST_ARRIVAL_INTERVAL
            && crew_at_work.is_some_and(|at_work| at_work <= *headcount)
            && (0.0..=f64::MAX).contains(materials)
            // Earlier builds offered the next two in another order, so either may be missing.
            && services.contains_key(&Service::Fabrication)
            && services.iter().all(|(&service, state)| state.is_possible(service))
            && construction.is_possible(services.get(&Service::Construction))
            && run.as_ref().is_none_or(Run::is_possible)
            && *pending_time < tuning::TIME_STEP
            && shortages.values().all(ShortageWatch::is_possible)
            && log.is_possible()
            && log.contains(Event::Launched) == construction.launch.is_some()
            && automation.is_possible(log, self.is_online(Service::Construction))
    }
}

impl Automation {
    fn is_possible(&self, log: &Log, is_construction_online: bool) -> bool {
        match self {
            Self::NotOffered => true,
            Self::Offered => log.contains(Event::FirstFullBalance),
            Self::Bought(CrewPlacement { is_on: _, order }) => {
                log.contains(Event::FirstFullBalance)
                    && Service::KEEPING_STATION_GOING
                        .iter()
                        .all(|service| order.contains(service))
                    && (is_construction_online || !order.contains(&Service::Construction))
                    && order.iter().collect::<BTreeSet<_>>().len() == order.len()
            }
        }
    }
}

impl Construction {
    /// `service` is how construction itself stands, which is shut down from the launch on. Its crew
    /// are checked here, as only a stage under way needs any.
    fn is_possible(&self, service: Option<&ServiceState>) -> bool {
        let Self {
            stages_finished,
            worked,
            launch,
        } = self;
        let online = match service {
            None | Some(ServiceState::Offered) => return *self == Self::default(),
            Some(ServiceState::ShutDown) => {
                return *stages_finished == Stage::ALL.len()
                    && worked.is_none()
                    && launch.as_ref().is_some_and(Launch::is_possible)
            }
            Some(ServiceState::Online(online)) => online,
        };
        launch.is_none()
            && *stages_finished <= Stage::ALL.len()
            && match (worked, self.stage_under_way()) {
                (Some(worked), Some(stage)) => {
                    *worked < tuning::stage_duration(stage)
                        && online.crew <= tuning::stage_crew(stage)
                }
                (None, _) => online.crew == 0,
                // Work on a stage there isn't.
                (Some(_), None) => false,
            }
    }
}

impl Launch {
    fn is_possible(&self) -> bool {
        let Self {
            name,
            lasted: _,
            materials_made,
            upgrades: _,
            crew: _,
        } = self;
        name::accepted(name) == Ok(name)
            && materials_made.is_none_or(|made| (0.0..=f64::MAX).contains(&made))
    }
}

impl Run {
    fn is_possible(&self) -> bool {
        let Self {
            lasted: _,
            materials_made,
        } = self;
        (0.0..=f64::MAX).contains(materials_made)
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
        let Self {
            events,
            // A save doesn't hold these.
            unreported: _,
        } = self;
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
            Self::ShutDown => service == Service::Construction,
            Self::Online(OnlineService {
                level,
                crew,
                // Only a limit the player can choose can be read.
                power_limit: _,
            }) => match service {
                Service::Construction => *level == tuning::STARTING_LEVEL,
                _ => is_possible_level(*level) && *crew <= tuning::crew_needed(service, *level),
            },
        }
    }

    fn crew(&self) -> u64 {
        match self {
            Self::Offered | Self::ShutDown => 0,
            Self::Online(online) => online.crew,
        }
    }
}

fn is_possible_level(level: u64) -> bool {
    (tuning::STARTING_LEVEL..=tuning::HIGHEST_COUNT).contains(&level)
}
