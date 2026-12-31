//! What the station reports as it happens, for the interface to react to.

mod common;

use std::time::Duration;

use game::{Action, Event, Part, Service, Station};

use common::{
    assign, bring_online, new_station, upgrade, with_everything_online, with_fabrication_online,
    with_materials,
};

const FABRICATION: Service = Service::Fabrication;

#[test]
fn a_new_station_has_nothing_to_report() {
    assert_eq!(new_station().take_events(), []);
}

#[test]
fn an_event_is_reported_once() {
    let mut station = new_station();
    bring_online(&mut station, FABRICATION).unwrap();

    assert_eq!(station.take_events(), [Event::BroughtOnline(FABRICATION)]);
    assert_eq!(station.take_events(), []);
}

#[test]
fn an_event_that_happens_again_is_reported_again() {
    let mut station = with_materials(&with_fabrication_online(), 1e6);
    for _ in 0..2 {
        upgrade(&mut station, Part::Reactor).unwrap();
        assert_eq!(station.take_events(), [Event::Upgraded(Part::Reactor)]);
    }
}

#[test]
fn events_are_reported_in_the_order_they_last_happened() {
    let mut station = with_materials(&with_everything_online(), 1e6);
    for part in [Part::Reactor, Part::Service(FABRICATION), Part::Reactor] {
        upgrade(&mut station, part).unwrap();
    }

    assert_eq!(
        station.take_events(),
        [
            Event::Upgraded(Part::Service(FABRICATION)),
            Event::Upgraded(Part::Reactor)
        ]
    );
}

#[test]
fn a_milestone_is_reported_only_the_first_time() {
    let mut station = Station::load(&with_everything_online().save()).unwrap();
    station.advance(Duration::from_secs(60));

    assert!(!station.take_events().contains(&Event::FirstFullBalance));
}

#[test]
fn refused_and_routine_actions_are_not_reported() {
    let mut station = with_fabrication_online();
    station.take_events();

    assign(&mut station, FABRICATION, 1).unwrap();
    upgrade(&mut station, Part::Reactor).unwrap_err();
    station
        .check(Action::BringOnline {
            service: FABRICATION,
        })
        .unwrap_err();

    assert_eq!(station.take_events(), []);
}

#[test]
fn checking_whether_an_action_is_allowed_reports_nothing() {
    let station = new_station();
    station
        .check(Action::BringOnline {
            service: FABRICATION,
        })
        .unwrap();

    assert_eq!(station.clone().take_events(), []);
}

#[test]
fn events_from_before_a_save_are_not_reported_after_resuming() {
    let station = with_fabrication_online();

    let mut resumed = Station::load(&station.save()).unwrap();

    assert_eq!(resumed.take_events(), []);
}
