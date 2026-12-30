//! What the station says needs attention most.

mod common;

use game::{Cause, Part, Service, Station, Status};

use common::{
    assign, limit_power, new_station, operation, settle, staff, staff_fully, upgrade,
    with_cooling_online, with_fabrication_half_staffed, with_fabrication_online, with_headcount,
    with_life_support_online, with_materials,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;

/// Asserts that the headline has every one of these words, and none of the others that would
/// name another service or cause.
fn assert_names(station: &Station, words: &[&str]) {
    let headline = station.view().headline;
    for word in words {
        assert!(headline.contains(word), "no \"{word}\" in: {headline}");
    }
    for word in [
        "Fabrication",
        "Cooling",
        "Life support",
        "power",
        "crew",
        "room",
        "limit",
    ] {
        assert!(
            words.contains(&word) || !headline.contains(word),
            "unexpected \"{word}\" in: {headline}"
        );
    }
}

#[test]
fn with_nothing_online_it_points_to_the_only_service_in_reach() {
    assert_names(&new_station(), &["awake", "Fabrication"]);
}

#[test]
fn a_service_short_of_crew_is_named_with_its_cause() {
    let station = with_fabrication_online();

    assert_names(&station, &["Fabrication", "needs crew", "crew"]);
}

#[test]
fn it_is_worded_more_strongly_when_the_service_is_badly_short() {
    let badly_short = with_fabrication_online().view().headline;

    let station = with_fabrication_half_staffed();

    assert_eq!(operation(&station, FABRICATION).status, Status::Strained);
    assert_ne!(station.view().headline, badly_short);
    assert_names(&station, &["Fabrication", "needs crew", "crew"]);
}

#[test]
fn with_every_online_service_running_fully_it_names_no_problem() {
    let mut station = with_fabrication_online();
    staff_fully(&mut station, FABRICATION);

    assert_names(&station, &[]);
    assert_ne!(station.view().headline, new_station().view().headline);
}

/// Asserts what holds a service back, so that a test which relies on it says so if tuning changes it.
fn assert_cause(station: &Station, service: Service, cause: Cause) {
    assert_eq!(operation(station, service).cause, Some(cause));
}

#[test]
fn a_shortage_of_power_is_named() {
    let mut station = with_materials(&with_fabrication_online(), 1e6);
    staff_fully(&mut station, FABRICATION);
    while operation(&station, FABRICATION).cause != Some(Cause::Power) {
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
        // Anyone left over goes to meet the new need.
        _ = assign(&mut station, FABRICATION, u64::MAX);
    }

    assert_names(&station, &["Fabrication", "needs power", "power"]);
}

#[test]
fn the_worst_off_of_several_services_is_named() {
    let mut station = with_cooling_online();
    assert_names(&station, &["Cooling", "needs crew", "crew"]);

    staff(&mut station, &[(COOLING, 1)]);
    settle(&mut station);

    assert_names(&station, &["Fabrication", "needs crew", "crew"]);
}

#[test]
fn a_service_held_by_the_players_limit_is_not_called_short() {
    let mut station = with_fabrication_online();
    staff_fully(&mut station, FABRICATION);
    for percent in [90, 50, 0] {
        limit_power(&mut station, FABRICATION, percent).unwrap();

        let limit = format!("{percent}%");
        assert_names(&station, &["Fabrication", "holding", "limit", &limit]);
        assert!(!station.view().headline.contains("needs"));
    }
}

#[test]
fn both_causes_are_named_when_they_are_equal() {
    let mut station = with_fabrication_half_staffed();
    limit_power(&mut station, FABRICATION, 50).unwrap();
    assert_cause(&station, FABRICATION, Cause::PowerLimitAndCrew);
    assert_names(
        &station,
        &["Fabrication", "holding", "limit", "needs crew", "crew"],
    );

    // With nobody at work and no power to be had, neither is to blame more than the other.
    let mut station = with_materials(&with_fabrication_online(), 1e30);
    while operation(&station, FABRICATION).cause != Some(Cause::PowerAndCrew) {
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }
    assert_names(
        &station,
        &["Fabrication", "needs power and crew", "power", "crew"],
    );
}

#[test]
fn a_service_whose_crew_are_crowded_is_said_to_need_room_and_not_crew() {
    let mut station = with_headcount(&with_life_support_online(), 50);
    staff(
        &mut station,
        &[(LIFE_SUPPORT, 1), (COOLING, 1), (FABRICATION, 50)],
    );
    settle(&mut station);
    let worst = operation(&station, COOLING);
    assert_eq!(worst.crew, 1, "cooling is fully staffed");

    let headline = station.view().headline;

    assert!(headline.contains("room"), "{headline}");
    assert!(!headline.contains("needs crew"), "{headline}");
}

#[test]
fn a_service_short_of_crew_is_said_to_need_whichever_of_room_and_crew_holds_it_back_more() {
    let mut station = with_headcount(&with_materials(&with_life_support_online(), 1e6), 12);
    while station.view().service(FABRICATION).unwrap().crew_needed < 5 {
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }
    limit_power(&mut station, COOLING, 0).unwrap();
    for _ in 0..10 {
        upgrade(&mut station, Part::Reactor).unwrap();
    }
    let needed = station.view().service(FABRICATION).unwrap().crew_needed;

    // Nobody runs life support, so there are far more crew than room.
    staff(&mut station, &[(FABRICATION, needed - 1)]);
    settle(&mut station);
    let staffed = (needed - 1) as f64 / needed as f64;
    assert!(station.view().crew.effectiveness < staffed);
    assert_cause(&station, FABRICATION, Cause::Room);

    staff(&mut station, &[(FABRICATION, 0), (COOLING, 1)]);
    assert_cause(&station, FABRICATION, Cause::Crew);

    // As the only service that isn't running fully, the headline is about it.
    let station = with_headcount(&with_fabrication_half_staffed(), 12);
    assert!(station.view().crew.effectiveness < 0.5);
    assert_names(&station, &["Fabrication", "room", "crew"]);
    assert!(!station.view().headline.contains("needs crew"));
}
