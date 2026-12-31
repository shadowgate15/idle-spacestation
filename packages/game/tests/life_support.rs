//! Making room for crew beyond the first two.

mod common;

use std::time::Duration;

use game::{Cause, Gain, Part, Service, Station, View};

use common::{
    assign, bring_online, limit_power, new_station, next_upgrade, operation, remove, settle, staff,
    upgrade, with_cooling_online, with_headcount, with_life_support_online, with_materials,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;

const SECOND: Duration = Duration::from_secs(1);
const LONG_ENOUGH_FOR_ANYONE: Duration = Duration::from_secs(3_600);

/// The first two crew run cooling and life support, which leaves room for more.
fn with_room() -> Station {
    let mut station = with_life_support_online();
    staff(&mut station, &[(LIFE_SUPPORT, 1), (COOLING, 1)]);
    station
}

#[test]
fn bringing_life_support_online_is_free() {
    let mut station = with_cooling_online();
    let before = station.view().materials.stock;

    bring_online(&mut station, LIFE_SUPPORT).unwrap();

    assert_eq!(station.view().materials.stock, before);
}

#[test]
fn life_support_stays_offered_when_crew_are_no_longer_short() {
    let mut station = with_headcount(&with_cooling_online(), 50);

    staff(&mut station, &[(FABRICATION, 10), (COOLING, 10)]);
    settle(&mut station);

    assert!(station.view().crew.unassigned > 0);
    assert!(station.view().service(LIFE_SUPPORT).is_some());
}

#[test]
fn emergency_reserves_always_support_the_first_two_crew() {
    let unstaffed = with_life_support_online();
    let mut starved = with_materials(&with_room(), 1e9);
    for _ in 0..20 {
        upgrade(&mut starved, Part::Service(FABRICATION)).unwrap();
    }
    settle(&mut starved);
    assert!(operation(&starved, LIFE_SUPPORT).efficiency > 0.0);

    for station in [new_station(), with_cooling_online(), unstaffed, starved] {
        let crew = station.view().crew;
        assert_eq!(crew.room, 2.0);
        assert!(crew.on_reserves);
        assert_eq!(crew.next_arrival, None);
    }
}

#[test]
fn room_follows_life_supports_efficiency() {
    let mut station = with_life_support_online();
    staff(&mut station, &[(LIFE_SUPPORT, 1)]);
    settle(&mut station);
    let partly = (
        operation(&station, LIFE_SUPPORT).efficiency,
        station.view().crew.room,
    );
    assign(&mut station, COOLING, 1).unwrap();
    settle(&mut station);
    let better = (
        operation(&station, LIFE_SUPPORT).efficiency,
        station.view().crew.room,
    );

    assert!(partly.0 < better.0);
    assert!(partly.1 > 2.0);
    assert!((partly.1 / partly.0 - better.1 / better.0).abs() < 1e-9);
    assert!(!station.view().crew.on_reserves);
}

#[test]
fn everyone_there_is_room_for_arrives_together_when_shown_and_stays_unassigned() {
    let mut station = with_room();
    // Until power has settled, there may not be room yet.
    station.advance(5 * SECOND);

    let before = station.view().crew;
    let due = before.next_arrival.unwrap();
    assert!(due > SECOND);
    assert!(before.arriving > 1);
    station.advance(due - SECOND);
    assert_eq!(station.view().crew.headcount, before.headcount);
    assert_eq!(station.view().crew.next_arrival, Some(SECOND));
    station.advance(SECOND);

    let after = station.view().crew;
    assert_eq!(after.headcount, before.headcount + before.arriving);
    assert_eq!(after.unassigned, before.unassigned + before.arriving);
    assert_eq!(after.headcount, after.room as u64);
    assert_eq!((after.next_arrival, after.arriving), (None, 0));
}

#[test]
fn a_later_group_has_the_whole_wait_ahead_of_it() {
    let mut station = with_materials(&with_room(), 1e9);
    let whole = station.view().crew.next_arrival;
    station.advance(LONG_ENOUGH_FOR_ANYONE);

    for part in [
        Part::Reactor,
        Part::Service(COOLING),
        Part::Service(LIFE_SUPPORT),
    ] {
        upgrade(&mut station, part).unwrap();
    }
    staff(&mut station, &[(LIFE_SUPPORT, 9), (COOLING, 9)]);

    assert!(station.view().crew.arriving > 0);
    assert_eq!(station.view().crew.next_arrival, whole);
}

#[test]
fn crew_stop_arriving_when_the_room_is_filled() {
    let mut station = with_room();

    station.advance(LONG_ENOUGH_FOR_ANYONE);

    let crew = station.view().crew;
    assert!(crew.headcount > 2);
    assert!(crew.headcount as f64 <= crew.room);
    assert!(crew.headcount as f64 + 1.0 > crew.room);
    assert_eq!(crew.next_arrival, None);
}

#[test]
fn without_room_arrivals_wait_and_nobody_leaves() {
    let mut station = with_room();
    station.advance(LONG_ENOUGH_FOR_ANYONE);
    let headcount = station.view().crew.headcount;

    remove(&mut station, LIFE_SUPPORT, 1).unwrap();
    station.advance(LONG_ENOUGH_FOR_ANYONE);

    let crew = station.view().crew;
    assert!((headcount as f64) > crew.room);
    assert_eq!(crew.headcount, headcount);
    assert_eq!(crew.next_arrival, None);
}

#[test]
fn an_arrival_interrupted_by_a_lack_of_room_carries_on_from_where_it_was() {
    let mut station = with_room();
    station.advance(5 * SECOND);
    let due = station.view().crew.next_arrival.unwrap();

    remove(&mut station, LIFE_SUPPORT, 1).unwrap();
    assert_eq!(station.view().crew.next_arrival, None);
    station.advance(LONG_ENOUGH_FOR_ANYONE);
    assign(&mut station, LIFE_SUPPORT, 1).unwrap();

    assert_eq!(station.view().crew.next_arrival, Some(due));
}

/// Every service is fully staffed, and then life support loses its crew.
fn with_too_little_room() -> Station {
    let mut station = with_headcount(&with_room(), 10);
    staff(
        &mut station,
        &[(LIFE_SUPPORT, 9), (COOLING, 9), (FABRICATION, 9)],
    );
    settle(&mut station);
    remove(&mut station, LIFE_SUPPORT, 9).unwrap();
    settle(&mut station);
    station
}

#[test]
fn without_enough_room_all_crew_work_less_effectively_in_proportion() {
    let station = with_too_little_room();

    let view = station.view();
    let expected = view.crew.room / view.crew.headcount as f64;
    assert!(expected < 1.0);
    assert!((view.crew.effectiveness - expected).abs() < 1e-9);
    for service in [COOLING, FABRICATION] {
        let running = operation(&station, service);
        // They have all the crew they need.
        assert_eq!(running.crew, view.service(service).unwrap().crew_needed);
        assert!(running.efficiency <= expected + 1e-9);
        assert!(running.efficiency > 0.0);
    }
    // Fabrication has more power than its crew can use.
    let fabrication = operation(&station, FABRICATION);
    let power_met = fabrication.power_drawn / view.service(FABRICATION).unwrap().power_needed;
    assert!(power_met > expected);
    assert!((fabrication.efficiency - expected).abs() < 1e-9);
    assert_eq!(fabrication.cause, Some(Cause::Room));
}

#[test]
fn crew_work_fully_while_there_is_room_for_them() {
    let mut station = with_room();
    assert_eq!(station.view().crew.effectiveness, 1.0);

    station.advance(LONG_ENOUGH_FOR_ANYONE);

    assert_eq!(station.view().crew.effectiveness, 1.0);
}

#[test]
fn life_supports_own_crew_are_not_slowed_by_a_lack_of_room() {
    let mut station = with_too_little_room();
    assert!(station.view().crew.effectiveness < 1.0);

    assign(&mut station, LIFE_SUPPORT, 9).unwrap();

    // Judged at once, before any room they make can have helped them.
    let view = station.view();
    let life_support = operation(&station, LIFE_SUPPORT);
    let power_met = life_support.power_drawn / view.service(LIFE_SUPPORT).unwrap().power_needed;
    assert!((life_support.efficiency - power_met).abs() < 1e-9);
    assert_ne!(life_support.cause, Some(Cause::Crew));
}

#[test]
fn staffing_life_support_lifts_the_station_out_of_a_deep_shortage() {
    // Far more crew than reserves support, so that cooling all but stops as well.
    let mut station = with_headcount(&with_materials(&with_too_little_room(), 1e9), 50);
    while next_upgrade(&station, Part::Service(LIFE_SUPPORT))
        .missing
        .is_empty()
        && operation(&station, LIFE_SUPPORT).level < 18
    {
        for part in [
            Part::Reactor,
            Part::Service(COOLING),
            Part::Service(LIFE_SUPPORT),
        ] {
            upgrade(&mut station, part).unwrap();
        }
    }
    staff(&mut station, &[(COOLING, 50), (FABRICATION, 50)]);
    settle(&mut station);
    let short = station.view();
    assert!(short.crew.effectiveness < 0.1);
    assert!(operation(&station, COOLING).efficiency < 0.1);
    // It holds steady rather than spiralling down.
    station.advance(LONG_ENOUGH_FOR_ANYONE);
    assert_eq!(station.view().crew, short.crew);
    assert_eq!(station.view().power, short.power);

    staff(
        &mut station,
        &[(LIFE_SUPPORT, 50), (COOLING, 50), (FABRICATION, 50)],
    );
    station.advance(Duration::from_secs(300));

    assert_eq!(station.view().crew.effectiveness, 1.0);
    for service in [LIFE_SUPPORT, COOLING, FABRICATION] {
        assert_eq!(operation(&station, service).efficiency, 1.0);
    }
}

#[test]
fn a_life_support_upgrade_adds_the_room_and_needs_it_showed() {
    let mut station = with_materials(&with_room(), 1e9);
    // Enough power that only life support's own crew could hold it back.
    for _ in 0..4 {
        upgrade(&mut station, Part::Reactor).unwrap();
        upgrade(&mut station, Part::Service(COOLING)).unwrap();
    }
    station = with_headcount(&station, 20);
    staff(&mut station, &[(LIFE_SUPPORT, 9), (COOLING, 9)]);
    settle(&mut station);
    let shown = next_upgrade(&station, Part::Service(LIFE_SUPPORT));
    let Gain::LifeSupport { room } = shown.gain else {
        panic!("a life support upgrade should make more room");
    };
    let before = station.view();
    assert_eq!(operation(&station, LIFE_SUPPORT).efficiency, 1.0);

    upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
    _ = assign(&mut station, LIFE_SUPPORT, 9);
    settle(&mut station);

    let after = station.view();
    let needs = |view: &View| {
        let life_support = view.service(LIFE_SUPPORT).unwrap();
        (life_support.power_needed, life_support.crew_needed)
    };
    assert_eq!(operation(&station, LIFE_SUPPORT).efficiency, 1.0);
    assert!(room > 0.0);
    assert!((after.crew.room - before.crew.room - room).abs() < 1e-9);
    assert!((needs(&after).0 - needs(&before).0 - shown.added_needs.power).abs() < 1e-9);
    assert_eq!(needs(&after).1, needs(&before).1 + shown.added_needs.crew);
}

#[test]
fn arrivals_do_not_depend_on_how_time_is_divided_or_on_saving_between() {
    let mut whole = with_room();
    let mut divided = whole.clone();
    let piece = Duration::from_millis(1_733);
    for _ in 0..50 {
        divided.advance(piece);
        divided = Station::load(&divided.save()).unwrap();
    }

    whole.advance(50 * piece);

    assert!(whole.view().crew.headcount > 2);
    assert_eq!(divided.view(), whole.view());
}

/// Life support is fully staffed at `level`, with all the power it wants.
fn with_life_support_running(level: u64) -> Station {
    let mut station = with_materials(&with_life_support_online(), 1e15);
    while station.view().power.wanted > station.view().reactor.output
        || station.view().reactor.level < level
    {
        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);
    }
    while operation(&station, LIFE_SUPPORT).level < level {
        upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
    }
    limit_power(&mut station, FABRICATION, 0).unwrap();
    limit_power(&mut station, COOLING, 0).unwrap();
    let needed = station.view().service(LIFE_SUPPORT).unwrap().crew_needed;
    let mut station = with_headcount(&station, needed.max(2));
    staff(&mut station, &[(LIFE_SUPPORT, needed)]);
    while operation(&station, LIFE_SUPPORT).efficiency < 1.0 {
        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);
    }
    station
}

#[test]
fn a_share_of_the_room_that_comes_to_a_whole_number_has_that_many_places() {
    for level in 1..=40 {
        let mut station = with_life_support_running(level);
        let full = station.view().crew.room;
        for percent in (10..=100).step_by(10) {
            limit_power(&mut station, LIFE_SUPPORT, percent).unwrap();

            let exact = full * f64::from(percent) / 100.0;
            let whole = exact.round();
            if (exact - whole).abs() < 1e-6 && whole >= 2.0 {
                let room = station.view().crew.room;
                assert!(room >= whole, "{room} at level {level} and {percent}%");
            }
        }
    }
}

#[test]
fn limiting_life_support_crowds_the_crew_and_pauses_arrivals_until_it_is_lifted() {
    let mut station = with_life_support_running(5);
    let room = station.view().crew.room as u64;
    // One place is still free.
    station = with_headcount(&station, room - 1);
    assert_eq!(station.view().crew.effectiveness, 1.0);
    assert!(station.view().crew.next_arrival.is_some());

    limit_power(&mut station, LIFE_SUPPORT, 50).unwrap();

    assert!(station.view().crew.effectiveness < 1.0);
    assert_eq!(station.view().crew.next_arrival, None);
    station.advance(LONG_ENOUGH_FOR_ANYONE);
    assert_eq!(station.view().crew.headcount, room - 1);

    limit_power(&mut station, LIFE_SUPPORT, 100).unwrap();

    assert_eq!(station.view().crew.effectiveness, 1.0);
    station.advance(LONG_ENOUGH_FOR_ANYONE);
    assert_eq!(station.view().crew.headcount, room);
}
