//! Growing one part of the station until the others have to grow too.

mod common;

use std::time::Duration;

use game::{Part, Service, Station};

use common::{
    at_its_best_after, best_next, crew_needed, grow, is_thriving, level, needed_before_fabrication,
    next_upgrade, settle, staff, staff_all, upgrade, with_everything_online, with_service_at,
    SERVICES,
};

const FABRICATION: Part = Part::Service(Service::Fabrication);

/// What an upgrade costs in Materials, its only cost for now.
fn cost(station: &Station, part: Part) -> f64 {
    next_upgrade(station, part).cost[0].amount
}

/// The station after each upgrade of good play, from when every service is first running fully to
/// when it has grown for hours.
fn well_played() -> Vec<Station> {
    let mut station = with_everything_online();
    let mut stages = vec![station.clone()];
    while level(&station, FABRICATION) < 25 {
        let next = best_next(&station);
        grow(&mut station, next);
        stages.push(station.clone());
    }
    stages
}

#[test]
fn upgrading_only_fabrication_runs_short_of_crew_or_power_within_two_upgrades() {
    for station in well_played() {
        // Even once everyone there is room for has arrived.
        let after = at_its_best_after(&station, &[FABRICATION; 2]);

        assert!(!is_thriving(&after), "{:#?}", station.view());
    }
}

#[test]
fn spare_crew_and_power_do_not_pile_up_in_a_well_played_station() {
    let stages = well_played();
    for station in &stages {
        let view = station.view();
        let needed: u64 = SERVICES
            .map(|service| crew_needed(station, service))
            .iter()
            .sum();
        let next = next_upgrade(station, FABRICATION).added_needs;

        assert!(
            view.crew.headcount.saturating_sub(needed) <= 2 * next.crew,
            "{view:#?}"
        );
    }

    let average_spare_power = |stages: &[Station]| {
        let spare = stages.iter().map(|station| {
            let power = station.view().power;
            power.spare / power.generated
        });
        spare.sum::<f64>() / stages.len() as f64
    };
    let (earlier, later) = stages.split_at(stages.len() / 2);
    assert!(average_spare_power(later) < 0.1);
    assert!(average_spare_power(later) <= average_spare_power(earlier));
}

#[test]
fn there_is_usually_a_cheaper_useful_upgrade_than_fabrications() {
    let stages = well_played();
    let (mut any, mut cheaper) = (0, 0);
    // The station as each level of fabrication begins, with the next one still to be saved for.
    for pair in stages.windows(2) {
        let [before, station] = pair else {
            unreachable!()
        };
        if level(before, FABRICATION) == level(station, FABRICATION) {
            continue;
        }
        any += 1;
        let useful = needed_before_fabrication(station);
        cheaper +=
            u32::from(useful.is_some_and(|part| cost(station, part) < cost(station, FABRICATION)));
    }

    assert!(any > 20);
    assert!(cheaper * 4 > any * 3, "{cheaper} of {any}");
}

/// In the playtest, fabrication was the only upgrade worth buying from here.
#[test]
fn the_station_from_the_playtest_has_a_cheaper_useful_upgrade_than_fabrications() {
    let save = include_str!("saves/version_5/before_retune/fabrication_ahead.json");
    let station = Station::load(save).unwrap();

    let useful = needed_before_fabrication(&station).unwrap();

    assert!(cost(&station, useful) < cost(&station, FABRICATION));
}

/// The most Materials the station can make each second with the crew aboard, however they are placed
/// among the services.
fn best_rate(station: &Station) -> f64 {
    let [making, cooling, supporting] = SERVICES;
    let orders = [
        [supporting, cooling, making],
        [supporting, making, cooling],
        [making, supporting, cooling],
        [making, cooling, supporting],
        [cooling, making, supporting],
        [cooling, supporting, making],
    ];
    let rates = orders.map(|order| {
        let mut tried = station.clone();
        staff(&mut tried, &order.map(|service| (service, u64::MAX)));
        settle(&mut tried);
        tried.view().materials.rate
    });
    rates.into_iter().fold(0.0, f64::max)
}

#[test]
fn cooling_or_life_support_at_half_the_level_of_fabrication_holds_the_station_back() {
    for station in well_played() {
        let fabrication = level(&station, FABRICATION);
        // Before this, half its level is only a level or two behind.
        if fabrication < 8 {
            continue;
        }
        for neglected in [Service::Cooling, Service::LifeSupport] {
            let behind = with_service_at(&station, neglected, fabrication / 2);

            let share = best_rate(&behind) / best_rate(&station);

            assert!(share > 0.0, "a shortage only slows the station");
            assert!(
                share < 0.75,
                "{share} with {neglected:?} behind {fabrication}"
            );
        }
    }
}

/// In a playtest, a player who could afford an upgrade waited minutes for the crew to run it.
#[test]
fn a_player_who_can_afford_an_upgrade_hardly_waits_for_crew_there_is_room_for() {
    const SECOND: Duration = Duration::from_secs(1);
    let mut station = with_everything_online();
    let (mut played, mut waited, mut longest) = (0, 0, 0);
    while level(&station, FABRICATION) < 25 {
        let next = best_next(&station);
        let mut waited_now = 0;
        loop {
            staff_all(&mut station);
            let offer = next_upgrade(&station, next);
            let needed: u64 = SERVICES
                .map(|service| crew_needed(&station, service))
                .iter()
                .sum();
            let crew = station.view().crew;
            let affordable = offer.missing.is_empty();
            let more_are_coming = crew.next_arrival.is_some();
            if affordable && (crew.headcount >= needed + offer.added_needs.crew || !more_are_coming)
            {
                break;
            }
            waited_now += u32::from(affordable);
            played += 1;
            station.advance(SECOND);
        }
        waited += waited_now;
        longest = longest.max(waited_now);
        upgrade(&mut station, next).unwrap();
    }

    assert!(longest <= 20, "waited {longest} s at once");
    assert!(waited * 50 < played, "waited {waited} s of {played} s");
}
