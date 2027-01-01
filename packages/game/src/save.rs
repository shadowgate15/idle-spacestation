//! Turning a station into text to be stored, and back.

use std::{collections::BTreeSet, error::Error, fmt, time::Duration};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{
    automation::{Automation, CrewPlacement},
    construction::{Construction, Stage},
    follow_up::Happening,
    launch::{Launch, Run},
    log::{Event, Log},
    name,
    reactor::Reactor,
    service::{OnlineService, Service, ServiceState},
    shortage::ShortageWatch,
    station::Station,
    tuning,
};

/// Changes what a save says about the station from how one version wrote it to how the next does, or
/// gives `None` if it can't because something in it is missing or damaged.
type Step = fn(&mut Map<String, Value>) -> Option<()>;

/// The earliest version that can still be read. No player has a save from before it.
const EARLIEST_VERSION: u64 = 5;

/// One step for each version after the earliest, in order. Adding one is what makes a new version.
/// "Changing what is saved" in the README says when that is needed, and what else to do.
const STEPS: [Step; 0] = [];

/// The version that this build writes.
const VERSION: u64 = EARLIEST_VERSION + STEPS.len() as u64;

/// The longest that any build has had crew take to arrive. A save may hold up to this, and loading
/// brings it down to what this build allows.
const LONGEST_ARRIVAL_INTERVAL: Duration = Duration::from_secs(30);

/// Only when a save was written, whatever else it holds.
#[derive(Deserialize)]
struct Written {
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

/// Why a station can't be resumed from a save. Displays as the station telling the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    /// It isn't a whole save, or it describes a station that can't exist.
    Unreadable,
    /// It is from a version of the game so early that this one can't read it.
    Incompatible,
    /// It is from a later version of the game than this. It may be a good save, so it must be kept
    /// until the game is updated.
    Newer,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            LoadError::Unreadable => {
                "My save is damaged and I can't read it. I have kept a copy and started over as a new station."
            }
            LoadError::Incompatible => {
                "My save is from another version of me. I have kept a copy and started over as a new station."
            }
            LoadError::Newer => {
                "My save is from a newer version of me, so I can't read it until I am updated."
            }
        })
    }
}

impl Error for LoadError {}

/// When a save was written, as the time since the start of 1970, or `None` if it doesn't say.
pub fn saved_at(text: &str) -> Option<Duration> {
    serde_json::from_str::<Written>(text).ok()?.saved_at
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
        let mut save: Value = serde_json::from_str(text).map_err(|_| LoadError::Unreadable)?;
        bring_up_to_date(&mut save, EARLIEST_VERSION, &STEPS)?;
        let save: Save<Self> = serde_json::from_value(save).map_err(|_| LoadError::Unreadable)?;
        let mut station = save.station;
        if !station.is_possible() {
            return Err(LoadError::Unreadable);
        }
        station.next_arrival_in = station.next_arrival_in.min(tuning::ARRIVAL_INTERVAL);
        // The order was saved before construction had a place in it.
        if station.is_online(Service::Construction) {
            station.add_to_order(Service::Construction);
        }
        station.follow_up(Happening::Loaded);
        Ok(station)
    }
}

/// Takes a save through every step after the version that wrote it, one version at a time. The first
/// step follows the `earliest` version.
fn bring_up_to_date(save: &mut Value, earliest: u64, steps: &[Step]) -> Result<(), LoadError> {
    let version = save.get("version").and_then(Value::as_u64);
    let version = version.ok_or(LoadError::Unreadable)?;
    let steps_taken = version
        .checked_sub(earliest)
        .ok_or(LoadError::Incompatible)?;
    let steps_ahead = usize::try_from(steps_taken)
        .ok()
        .and_then(|taken| steps.get(taken..))
        .ok_or(LoadError::Newer)?;

    for (step, next_version) in steps_ahead.iter().zip(version + 1..) {
        let station = save.get_mut("station").and_then(Value::as_object_mut);
        station.and_then(step).ok_or(LoadError::Unreadable)?;
        save["version"] = next_version.into();
    }
    Ok(())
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

#[cfg(test)]
mod tests {
    use std::fs;

    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;
    use crate::{automation::CrewPlacement, shortage::Shortage, upgrade::Part};

    /// Pretend versions, each of which relies on what the one before it did: 3 to 4 renames a
    /// field, and 4 to 5 counts in tenths.
    const PRETEND_STEPS: [Step; 2] = [
        |station| {
            let ore = station.remove("ore")?;
            station.insert("materials".to_owned(), ore);
            Some(())
        },
        |station| {
            let materials = station.get_mut("materials")?;
            *materials = json!(materials.as_u64()? * 10);
            Some(())
        },
    ];

    fn brought_up_to_date(mut save: Value) -> Result<Value, LoadError> {
        bring_up_to_date(&mut save, 3, &PRETEND_STEPS).map(|()| save)
    }

    #[test]
    fn an_older_save_takes_every_step_after_its_own_version() {
        let now = json!({ "version": 5, "saved_at": 9, "station": { "materials": 70 } });

        for older in [
            json!({ "version": 3, "saved_at": 9, "station": { "ore": 7 } }),
            json!({ "version": 4, "saved_at": 9, "station": { "materials": 7 } }),
            now.clone(),
        ] {
            assert_eq!(brought_up_to_date(older), Ok(now.clone()));
        }
    }

    #[test]
    fn a_save_from_outside_the_known_versions_takes_no_step() {
        for (version, error) in [
            (2, LoadError::Incompatible),
            (6, LoadError::Newer),
            (u64::MAX, LoadError::Newer),
        ] {
            let save = json!({ "version": version, "station": { "ore": 7 } });
            assert_eq!(brought_up_to_date(save), Err(error));
        }
    }

    #[test]
    fn an_older_save_that_a_step_cannot_follow_is_unreadable() {
        for save in [
            json!({ "version": 3, "station": {} }),
            json!({ "version": 3, "station": [] }),
            json!({ "version": 3 }),
            json!({ "version": 4, "station": { "materials": "lots" } }),
        ] {
            assert_eq!(brought_up_to_date(save), Err(LoadError::Unreadable));
        }
    }

    /// An earlier build of the same version would call a save with anything new in it damaged, and
    /// start over. Only a new version number tells it to leave the save alone.
    #[test]
    fn what_a_save_can_hold_only_changes_with_the_version() {
        let path = format!(
            "{}/tests/saves/version_{VERSION}/format.txt",
            env!("CARGO_MANIFEST_DIR")
        );
        let written_down = fs::read_to_string(&path).unwrap_or_default();

        let format = format();

        assert!(
            written_down.lines().eq(format.lines()),
            "What a save can hold is not what {path} says. See \"Changing what is saved\" in \
             packages/game/README.md. It can now hold:\n{format}"
        );
    }

    /// Every field and name that a save can hold. It doesn't say what each field's value can be.
    /// List every new type that a save holds here, or later changes inside it go unnoticed.
    fn format() -> String {
        [
            names::<Save<Station>>("Save"),
            names::<Station>("Station"),
            names::<Reactor>("Reactor"),
            names::<Service>("Service"),
            names::<ServiceState>("ServiceState"),
            names::<OnlineService>("OnlineService"),
            names::<Automation>("Automation"),
            names::<CrewPlacement>("CrewPlacement"),
            names::<Construction>("Construction"),
            names::<Stage>("Stage"),
            names::<Launch>("Launch"),
            names::<Run>("Run"),
            names::<Shortage>("Shortage"),
            names::<ShortageWatch>("ShortageWatch"),
            names::<Event>("Event"),
            names::<Part>("Part"),
        ]
        .concat()
    }

    /// The fields or variants of a type, which it lists when it is given one that it doesn't have.
    fn names<T: DeserializeOwned>(of: &str) -> String {
        let error = serde_json::from_value::<T>(json!({ "?": null })).err();
        let error = error.expect("nothing has this name").to_string();
        let (_, names) = error
            .split_once(", expected ")
            .unwrap_or_else(|| panic!("{of} accepts any name: {error}"));
        format!("{of}: {names}\n")
    }
}
