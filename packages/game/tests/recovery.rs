//! Whatever the player does, the station can always be brought back.

mod common;

use std::time::Duration;

use game::{Action, Part, PowerLimit, ReactorCooling, Service, Station};

use common::{
    bring_online, is_online, is_thriving, level, limit_power, new_station, next_upgrade, operation,
    save_up_for, settle, staff, upgrade, with_fabrication_online, with_materials, SERVICES,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;
const PARTS: [Part; 4] = [
    Part::Reactor,
    Part::Service(FABRICATION),
    Part::Service(COOLING),
    Part::Service(LIFE_SUPPORT),
];

const MINUTE: Duration = Duration::from_secs(60);
/// However careless the play before it, a longer recovery than this would feel like being stuck.
const AN_HOUR: Duration = Duration::from_secs(3_600);
const EVERYONE: u64 = u64::MAX;

/// A way of playing that a player could follow from anywhere, by reading the screen: help
/// whatever is short, and otherwise make the Materials for the upgrade that would help. It
/// returns how long it took until the station was thriving, or `None` if that took too long.
fn recover(station: &mut Station, patience: Duration) -> Option<Duration> {
    let mut taken = Duration::ZERO;
    let mut wait = |station: &mut Station, time: Duration| {
        station.advance(time);
        taken += time;
        taken <= patience
    };
    loop {
        for service in SERVICES {
            _ = bring_online(station, service);
            _ = limit_power(station, service, 100);
        }

        // Room first, then power, then Materials.
        let needs_first = [LIFE_SUPPORT, COOLING, FABRICATION];
        staff(station, &needs_first.map(|service| (service, EVERYONE)));
        if !wait(station, MINUTE / 2) {
            return None;
        }
        // Until nobody else arrives, and those who did have settled in.
        let mut headcount = 0;
        while !is_thriving(station) && station.view().crew.headcount != headcount {
            headcount = station.view().crew.headcount;
            staff(station, &needs_first.map(|service| (service, EVERYONE)));
            if !wait(station, MINUTE / 2) {
                return None;
            }
        }
        if is_thriving(station) {
            return Some(taken);
        }

        let view = station.view();
        let helpful = if SERVICES
            .into_iter()
            .any(|service| !is_online(station, service))
        {
            // Growth is what brings the next service within reach.
            Part::Service(FABRICATION)
        } else if view.power.shortfall == 0.0 {
            Part::Service(LIFE_SUPPORT)
        } else if view.reactor.cooling == ReactorCooling::HoldingBack
            && operation(station, COOLING).efficiency > 0.5
        {
            Part::Service(COOLING)
        } else {
            Part::Reactor
        };

        let ways_to_work = [
            needs_first,
            [FABRICATION, COOLING, LIFE_SUPPORT],
            [FABRICATION, LIFE_SUPPORT, COOLING],
            [COOLING, FABRICATION, LIFE_SUPPORT],
        ]
        .map(|order| {
            let mut tried = station.clone();
            staff(&mut tried, &order.map(|service| (service, EVERYONE)));
            settle(&mut tried);
            (tried.view().materials.rate, order)
        });
        let best = ways_to_work
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
            .1;
        staff(station, &best.map(|service| (service, EVERYONE)));
        while !next_upgrade(station, helpful).missing.is_empty() {
            if !wait(station, MINUTE / 2) {
                return None;
            }
        }
        upgrade(station, helpful).unwrap();
    }
}

/// Repeatable choices, so that a failure can be reproduced from its seed.
struct Choices(u64);

impl Choices {
    /// A number below `count`, by xorshift.
    fn below(&mut self, count: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) % count
    }

    fn one_of<T: Copy>(&mut self, options: &[T]) -> T {
        options[self.below(options.len() as u64) as usize]
    }
}

/// Plays on carelessly: any action at any time, with a taste for upgrading `favorite`.
fn play_carelessly(station: &mut Station, seed: u64, favorite: Option<Part>) {
    // Spreads neighboring seeds apart, and is never 0, which xorshift can't leave.
    let mut choices = Choices(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..choices.below(150) {
        let service = choices.one_of(&SERVICES);
        let count = choices.one_of(&[1, 1, 2, 10]);
        let part = match favorite {
            Some(part) if choices.below(4) > 0 => part,
            _ => choices.one_of(&PARTS),
        };
        let limit = PowerLimit::from_percent(choices.one_of(&[0, 0, 10, 50, 100])).unwrap();
        // Refusals are part of careless play.
        _ = station.apply(match choices.below(9) {
            0 => Action::BringOnline { service },
            1..=3 => Action::AssignCrew { service, count },
            4 => Action::RemoveCrew { service, count },
            5 => Action::LimitPower { service, limit },
            _ => Action::Upgrade { part },
        });
        station.advance(Duration::from_secs(choices.one_of(&[0, 0, 1, 10, 60, 300])));
    }
}

/// A station played well until every part has reached a level of `target`.
fn grown_to(target: u64) -> Station {
    let mut station = new_station();
    recover(&mut station, AN_HOUR).unwrap();
    for part in PARTS.into_iter().cycle() {
        if PARTS
            .into_iter()
            .all(|part| level(&station, part) >= target)
        {
            break;
        }
        if level(&station, part) < target {
            save_up_for(&mut station, part);
            upgrade(&mut station, part).unwrap();
            recover(&mut station, AN_HOUR).unwrap();
        }
    }
    station
}

/// How bad things got across a search, so that a search which never meets trouble fails.
#[derive(Default)]
struct Trouble {
    starved_of_power: u32,
    far_too_little_room: u32,
    both: u32,
}

impl Trouble {
    fn note(&mut self, station: &Station) {
        let view = station.view();
        let starved = view.power.generated < view.power.wanted / 3.0;
        let crowded = view.crew.effectiveness < 0.5;
        self.starved_of_power += u32::from(starved);
        self.far_too_little_room += u32::from(crowded);
        self.both += u32::from(starved && crowded);
    }
}

/// Plays carelessly from `start` in many ways, and brings the station back from each.
fn search_from(start: &Station) -> Trouble {
    let favorites = [None].into_iter().chain(PARTS.map(Some));
    let mut trouble = Trouble::default();
    for favorite in favorites {
        for seed in 0..60 {
            let mut station = start.clone();
            play_carelessly(&mut station, seed, favorite);
            trouble.note(&station);
            let left = station.view();

            let taken = recover(&mut station, AN_HOUR);

            assert!(
                taken.is_some(),
                "no recovery from seed {seed}, favoring {favorite:?}: {left:#?}"
            );
        }
    }
    trouble
}

#[test]
fn careless_play_from_the_start_never_leaves_a_station_unable_to_recover() {
    let trouble = search_from(&new_station());

    assert!(trouble.starved_of_power > 0);
}

#[test]
fn careless_play_with_a_small_crew_never_leaves_a_station_unable_to_recover() {
    let trouble = search_from(&grown_to(2));

    assert!(trouble.starved_of_power > 0);
    assert!(trouble.far_too_little_room > 0);
}

#[test]
fn careless_play_with_a_larger_crew_never_leaves_a_station_unable_to_recover() {
    let trouble = search_from(&grown_to(6));

    assert!(trouble.far_too_little_room > 0);
    assert!(trouble.both > 0);
}

/// Saves written by the game when it still offered cooling before life support, one from each stage
/// of a station's opening.
const SAVES_WITH_COOLING_FIRST: [&str; 3] = [
    include_str!("saves/version_5/cooling_first/fabrication_upgraded.json"),
    include_str!("saves/version_5/cooling_first/cooling_offered.json"),
    include_str!("saves/version_5/cooling_first/cooling_online.json"),
];

#[test]
fn a_station_saved_when_cooling_was_offered_first_is_offered_life_support_and_can_thrive() {
    for save in SAVES_WITH_COOLING_FIRST {
        let mut station = Station::load(save).unwrap();
        let loaded = station.view();
        assert!(loaded.service(LIFE_SUPPORT).is_some(), "{loaded:#?}");

        let taken = recover(&mut station, AN_HOUR);

        assert!(taken.is_some(), "no recovery from {loaded:#?}");
    }
}

/// Saves written before services were retuned to need more crew and power: the station from the
/// playtest, with fabrication far ahead, and two that grew for an hour, one well and one carelessly.
const SAVES_BEFORE_THE_RETUNE: [&str; 3] = [
    include_str!("saves/version_5/before_retune/fabrication_ahead.json"),
    include_str!("saves/version_5/before_retune/well_played_for_an_hour.json"),
    include_str!("saves/version_5/before_retune/only_fabrication_for_an_hour.json"),
];

#[test]
fn a_station_saved_before_services_needed_more_still_loads_and_can_thrive() {
    for save in SAVES_BEFORE_THE_RETUNE {
        let mut station = Station::load(save).unwrap();
        let loaded = station.view();

        let taken = recover(&mut station, AN_HOUR);

        assert!(taken.is_some(), "no recovery from {loaded:#?}");
    }
}

/// Saves written when crew arrived one at a time, up to 30 seconds apart, and when cooling and life
/// support each ran fully with one crew member fewer. All their crew were at work.
const SAVES_BEFORE_CREW_CAME_IN_GROUPS: [&str; 3] = [
    include_str!("saves/version_5/before_crew_groups/well_played_for_five_minutes.json"),
    include_str!("saves/version_5/before_crew_groups/well_played_for_an_hour.json"),
    include_str!("saves/version_5/before_crew_groups/only_fabrication_for_an_hour.json"),
];

#[test]
fn a_station_saved_before_crew_came_in_groups_still_runs_and_can_thrive() {
    for save in SAVES_BEFORE_CREW_CAME_IN_GROUPS {
        let mut station = Station::load(save).unwrap();
        settle(&mut station);
        let untouched = station.view();
        assert!(untouched.materials.rate > 0.0, "{untouched:#?}");

        let taken = recover(&mut station, AN_HOUR);

        assert!(taken.is_some(), "no recovery from {untouched:#?}");
    }
}

/// Stations whose services have just come within reach, after each way of growing that far. Any of
/// those offered may be online, and the first two crew may be anywhere. All Materials have been spent.
fn openings() -> Vec<Station> {
    let mut openings = Vec::new();
    let fabrication = Part::Service(FABRICATION);
    for upgrades in [
        &[fabrication][..],
        &[fabrication, fabrication],
        &[Part::Reactor, fabrication],
    ] {
        let mut station = with_fabrication_online();
        staff(&mut station, &[(FABRICATION, 2)]);
        for &part in upgrades {
            save_up_for(&mut station, part);
            upgrade(&mut station, part).unwrap();
        }
        let station = with_materials(&station, 0.0);
        for services in [
            &[][..],
            &[LIFE_SUPPORT],
            &[COOLING],
            &[LIFE_SUPPORT, COOLING],
        ] {
            let mut station = station.clone();
            // What can't be reached or staffed is left as it is, so some openings are the same.
            for &service in services {
                _ = bring_online(&mut station, service);
            }
            for making in 0..=2 {
                for supporting in 0..=2 - making {
                    for cooling in 0..=2 - making - supporting {
                        let mut station = station.clone();
                        staff(
                            &mut station,
                            &[
                                (FABRICATION, making),
                                (LIFE_SUPPORT, supporting),
                                (COOLING, cooling),
                            ],
                        );
                        openings.push(station);
                    }
                }
            }
        }
    }
    openings
}

#[test]
fn no_order_of_bringing_services_online_and_placing_the_first_crew_leaves_a_station_stuck() {
    for mut station in openings() {
        // Long enough for whatever the player left short to have done its worst.
        station.advance(AN_HOUR);
        let left = station.view();

        let taken = recover(&mut with_materials(&station, 0.0), AN_HOUR / 4);

        assert!(taken.is_some(), "no recovery from {left:#?}");
    }
}

#[test]
fn a_new_station_can_reach_all_three_services() {
    let mut station = new_station();
    let taken = recover(&mut station, AN_HOUR).unwrap();

    assert!(taken <= Duration::from_secs(1_800), "it took {taken:?}");
    assert!(station.view().crew.headcount > 2);
}
