//! Every starting value, cost, rate and threshold, so the game can be tuned in one place.
//!
//! Power is in kW, rates are per second, and thresholds are fractions.

use std::time::Duration;

use crate::{
    construction::Stage,
    materials::{Resource, ResourceAmount},
    service::Service,
    upgrade::Part,
};

/// Time advances in steps of this length. Shorter steps are smoother but cost more.
pub(crate) const TIME_STEP: Duration = Duration::from_millis(100);

/// The share of the gap to its new level that the reactor's output closes in each time step. At
/// ten steps a second, this closes nearly all of it in one second.
pub(crate) const OUTPUT_CHANGE_PER_STEP: f64 = 0.35;
/// How near its new level the output counts as having reached it, as a fraction of that level.
pub(crate) const OUTPUT_SETTLED_WITHIN: f64 = 0.001;

/// From this much time on, it is worth checking whether every step would be the same, so that a long
/// absence doesn't keep the player waiting.
pub(crate) const CUT_SHORT_FROM: Duration = Duration::from_secs(60 * 60);

/// When the calendar is further ahead of a timer than this, the timer stopped while the computer slept.
pub(crate) const CLOCKS_AGREE_WITHIN: Duration = Duration::from_secs(1);

/// The player isn't told about an absence shorter than this.
pub(crate) const SHORTEST_ABSENCE_MENTIONED: Duration = Duration::from_secs(5 * 60);

/// Where levels and headcount stop rising. They rise a little at a time, so play never gets near it,
/// but an edited save can. Up to here they are exact as `f64`, and arithmetic on them can't overflow.
pub(crate) const HIGHEST_COUNT: u64 = 1 << f64::MANTISSA_DIGITS;

pub(crate) const STARTING_CREW: u64 = 2;
/// The crew who leave with a new station, which begins with as many as this one did. The log's line
/// about the launch (`log.rs`), the farewell (`launch.rs`) and the Launch button (`launch.rs` in `ui`)
/// say "two", so change them along with it.
pub(crate) const CREW_LEAVING_AT_LAUNCH: u64 = STARTING_CREW;
/// The crew that emergency reserves always support, whatever life support does.
pub(crate) const EMERGENCY_RESERVES_ROOM: f64 = 2.0;
/// How long crew take to arrive once there is room. Everyone there is room for arrives together, so
/// that a player who can afford an upgrade doesn't wait long for the crew to run it.
pub(crate) const ARRIVAL_INTERVAL: Duration = Duration::from_secs(15);

pub(crate) const STARTING_MATERIALS: f64 = 5.0;

pub(crate) const STARTING_LEVEL: u64 = 1;

/// The most characters the player can give the station's name, so that it fits on screen.
pub(crate) const LONGEST_NAME: usize = 32;

/// How fast amounts grow as a part's level rises: the powers given to `grown`. The power
/// that parts give, allow and need grows together, and costs grow faster than anything. The
/// reactor's minimum output lags behind its capacity, so cooling matters more at each level.
///
/// Power grows more slowly than Materials do, so that one part upgraded far ahead of the rest
/// doesn't starve them for long.
const FABRICATION_GROWTH: f64 = 2.0;
const POWER_GROWTH: f64 = 1.5;
const MINIMUM_OUTPUT_GROWTH: f64 = 0.9;
/// Room rises by the same amount at each level, as the need for crew does. If it grew as fast as
/// power, life support would soon never need another upgrade.
const ROOM_GROWTH: f64 = 1.0;
const COST_GROWTH: f64 = 3.0;

/// An amount that is `base` at the first level. It is a power of the level rather than an
/// exponential, so it is finite at every level.
fn grown(base: f64, level: u64, growth: f64) -> f64 {
    base * ((level as f64 + 1.0) / 2.0).powf(growth)
}

/// What the reactor gives without any cooling. At the first level it covers fabrication's first
/// upgrade, which leaves crew short and so brings life support, but not running life support as
/// well, which brings cooling.
pub(crate) fn reactor_minimum_output(level: u64) -> f64 {
    grown(4.7, level, MINIMUM_OUTPUT_GROWTH)
}

pub(crate) fn reactor_capacity(level: u64) -> f64 {
    grown(12.0, level, POWER_GROWTH)
}

/// Materials made each second when fabrication runs fully.
pub(crate) fn fabrication_rate(level: u64) -> f64 {
    grown(0.65, level, FABRICATION_GROWTH)
}

/// The reactor output that cooling allows above the minimum when it runs fully.
pub(crate) fn cooling_capacity(level: u64) -> f64 {
    grown(8.0, level, POWER_GROWTH)
}

/// The crew that life support has room for when it runs fully.
pub(crate) fn life_support_room(level: u64) -> f64 {
    grown(8.0, level, ROOM_GROWTH)
}

/// The power a service needs to run fully. Together, services at the same level need about two thirds
/// of the reactor's capacity, so a reactor or cooling left far behind fabrication holds it back.
/// Fabrication's first upgrade must fit within the reactor's first minimum output.
pub(crate) fn power_needed(service: Service, level: u64) -> f64 {
    let base = match service {
        Service::Fabrication => 2.55,
        Service::Cooling => 3.0,
        Service::LifeSupport => 2.0,
        // Its stages need it instead.
        Service::Construction => 0.0,
    };
    grown(base, level, POWER_GROWTH)
}

/// The crew a service needs to run fully. Fabrication needs the most, so that the room from a life
/// support upgrade is used up within two of its upgrades.
///
/// An upgrade raises what a service gives by at least as much as it raises the crew it needs, so a
/// service never gives less for being upgraded before the crew for it arrive. Each crew member at
/// life support makes room for four at every level.
pub(crate) fn crew_needed(service: Service, level: u64) -> u64 {
    match service {
        Service::Fabrication => 2 * level,
        Service::Cooling | Service::LifeSupport => level + 1,
        // Its stages need them instead.
        Service::Construction => 0,
    }
}

/// What it costs to take a part on from `level`, in whole amounts. Life support costs least,
/// so that there is often a cheaper upgrade worth buying while saving for fabrication's. It is `None`
/// for construction, which can't be upgraded.
pub(crate) fn upgrade_cost(part: Part, level: u64) -> Option<Vec<ResourceAmount>> {
    let base = match part {
        Part::Reactor => 20.0,
        Part::Service(Service::Fabrication) => 15.0,
        Part::Service(Service::Cooling) => 15.0,
        Part::Service(Service::LifeSupport) => 12.0,
        Part::Service(Service::Construction) => return None,
    };
    Some(vec![ResourceAmount {
        resource: Resource::Materials,
        amount: grown(base, level, COST_GROWTH).round(),
    }])
}

/// What it costs for the station to place crew itself. It is about as much as fabrication's next
/// upgrade when it is offered.
pub(crate) fn automation_cost() -> Vec<ResourceAmount> {
    vec![ResourceAmount {
        resource: Resource::Materials,
        amount: 400.0,
    }]
}

/// The order that services get crew in until the player changes it. Life support is first because
/// without it nobody new arrives, and cooling before fabrication because it brings power. Construction
/// comes after these once it is online.
pub(crate) const STARTING_ORDER: [Service; 3] =
    [Service::LifeSupport, Service::Cooling, Service::Fabrication];

/// The headcount at which construction is offered. It is large enough that the first stage isn't out
/// of reach by then.
pub(crate) const CONSTRUCTION_OFFERED_FROM: u64 = 150;

/// What it costs to start a stage. Each stage costs more, needs more and takes longer than the one
/// before, so that the station has to grow between them.
///
/// These costs decide how long a first run takes: about three days for a player who comes a few times
/// a day, and at least two for one who never leaves. Growing enough to support a stage costs more than
/// half as much again, and more the further the station has already grown, so measure any change.
pub(crate) fn stage_cost(stage: Stage) -> Vec<ResourceAmount> {
    let amount = match stage {
        Stage::Frame => 3e6,
        Stage::Reactor => 6e6,
        Stage::LifeSupport => 11e6,
        Stage::Fabrication => 18e6,
    };
    vec![ResourceAmount {
        resource: Resource::Materials,
        amount,
    }]
}

/// The crew that construction needs to work on a stage fully.
pub(crate) fn stage_crew(stage: Stage) -> u64 {
    match stage {
        Stage::Frame => 20,
        Stage::Reactor => 35,
        Stage::LifeSupport => 50,
        Stage::Fabrication => 70,
    }
}

/// The power that construction needs to work on a stage fully.
pub(crate) fn stage_power(stage: Stage) -> f64 {
    match stage {
        Stage::Frame => 60.0,
        Stage::Reactor => 130.0,
        Stage::LifeSupport => 220.0,
        Stage::Fabrication => 330.0,
    }
}

/// How long a stage takes at full efficiency, which should fit between two visits of a player who
/// comes a few times a day.
pub(crate) fn stage_duration(stage: Stage) -> Duration {
    const HOUR: Duration = Duration::from_secs(60 * 60);
    match stage {
        Stage::Frame => HOUR * 4,
        Stage::Reactor => HOUR * 5,
        Stage::LifeSupport => HOUR * 6,
        Stage::Fabrication => HOUR * 8,
    }
}

/// How far apart the power limits a player can choose are. 100 must be a multiple of it.
pub(crate) const POWER_LIMIT_STEP_PERCENT: u8 = 10;

/// The lowest efficiency at which a service is strained rather than badly short.
pub(crate) const STRAINED_FROM: f64 = 0.5;

/// The station remarks on running short once it has less than this share of what it wants, and on
/// having enough again only once it has all of it.
pub(crate) const SHORTAGE_NOTICED_BELOW: f64 = 0.95;
/// How long a shortage must have started or cleared for before the station remarks on it.
pub(crate) const SHORTAGE_NOTICED_AFTER: Duration = Duration::from_secs(5);

/// The headcount that the log marks as a milestone once the station reaches or passes it.
pub(crate) const CREW_MILESTONE: u64 = 50;

/// The headcounts at which the log hints that the station could launch another.
pub(crate) const FIRST_LAUNCH_HINT_CREW: u64 = 25;
pub(crate) const SECOND_LAUNCH_HINT_CREW: u64 = 100;

/// How close together a service's needs must be met for it to be equally short on both.
/// Efficiency is shown in whole percent, so a smaller difference couldn't be seen anyway.
pub(crate) const EQUALLY_SHORT_WITHIN: f64 = 0.005;
