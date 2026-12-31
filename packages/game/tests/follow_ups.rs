//! The order in which hints, offers and crew placement follow what happens to the station.

mod common;

use std::time::Duration;

use game::{Event, Part, Service, Station};
use serde_json::{json, Value};

use common::{
    bring_online, staff_all, upgrade, with_fabrication_online, with_materials,
    LARGE_BEFORE_CONSTRUCTION,
};

const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;
const COOLING: Service = Service::Cooling;
const CONSTRUCTION: Service = Service::Construction;

/// The length of one time step, so that everything in it happens at once.
const A_STEP: Duration = Duration::from_millis(100);

/// A large station with some of its save replaced, each part named by its JSON pointer. Play brings
/// its hints and offers one by one, so this is how several come to be due at once.
fn large_station_with(changes: &[(&str, Value)]) -> Station {
    let mut save: Value = serde_json::from_str(LARGE_BEFORE_CONSTRUCTION).unwrap();
    for (field, value) in changes {
        *save.pointer_mut(field).unwrap() = value.clone();
    }
    Station::load(&save.to_string()).unwrap()
}

fn online(level: u64) -> Value {
    json!({ "Online": { "level": level, "crew": 0, "power_limit": 100 } })
}

/// One time step before a group arrives that is large enough for the last hint and for
/// construction. Every service is fully staffed by hand, which the station hasn't noticed yet.
fn before_a_large_group_arrives() -> Station {
    let mut station = large_station_with(&[
        ("/station/headcount", json!(90)),
        (
            "/station/next_arrival_in",
            json!({ "secs": 0, "nanos": 100_000_000 }),
        ),
        ("/station/services/Fabrication", online(1)),
        ("/station/services/Cooling", online(1)),
        ("/station/services/LifeSupport/Online/crew", json!(0)),
        ("/station/automation", json!("NotOffered")),
        ("/station/log", json!(["Woke", "CrewMilestone"])),
    ]);
    staff_all(&mut station);
    station.take_events();
    station
}

#[test]
fn arrivals_bring_the_hint_before_the_offers() {
    let mut station = before_a_large_group_arrives();

    station.advance(A_STEP);

    assert_eq!(
        station.take_events(),
        [
            Event::Arrived,
            Event::SecondLaunchHint,
            Event::Offered(CONSTRUCTION),
            // Noticed once the step is over, and only then does it bring its own offer.
            Event::FirstFullBalance,
            Event::AutomationOffered,
        ]
    );
}

/// A large save that was given no hint and offered nothing but these services.
fn loaded_with(services: Value) -> Vec<Event> {
    let mut station = large_station_with(&[
        ("/station/services", services),
        ("/station/automation", json!("NotOffered")),
        ("/station/log", json!(["Woke", "FirstFullBalance"])),
    ]);
    station.take_events()
}

#[test]
fn loading_brings_the_hint_before_the_offers() {
    // Fabrication alone needs more crew and power than there are, but calls for only one of the
    // two services at a time.
    assert_eq!(
        loaded_with(json!({ "Fabrication": online(1000) })),
        [
            Event::SecondLaunchHint,
            Event::Offered(LIFE_SUPPORT),
            Event::Offered(CONSTRUCTION),
            Event::AutomationOffered,
        ]
    );
    assert_eq!(
        loaded_with(json!({ "Fabrication": online(1000), "LifeSupport": "Offered" })),
        [
            Event::SecondLaunchHint,
            Event::Offered(COOLING),
            Event::Offered(CONSTRUCTION),
            Event::AutomationOffered,
        ]
    );
}

/// Otherwise the player would be offered both within a moment.
#[test]
fn time_passing_never_offers_cooling_to_a_station_that_was_just_offered_life_support() {
    let mut station = large_station_with(&[
        ("/station/services", json!({ "Fabrication": online(1000) })),
        ("/station/automation", json!("NotOffered")),
    ]);
    let is_offered = |station: &Station, service| station.view().service(service).is_some();
    assert!(is_offered(&station, LIFE_SUPPORT));

    station.advance(Duration::from_secs(86_400));
    assert!(!is_offered(&station, COOLING));

    bring_online(&mut station, LIFE_SUPPORT).unwrap();
    assert!(is_offered(&station, COOLING));
}

/// No action adds crew, so none can bring a hint.
#[test]
fn an_action_is_logged_before_the_offer_it_brings() {
    let mut station = with_materials(&with_fabrication_online(), 1e6);
    station.take_events();

    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    bring_online(&mut station, LIFE_SUPPORT).unwrap();

    assert_eq!(
        station.take_events(),
        [
            Event::Upgraded(Part::Service(FABRICATION)),
            Event::Offered(LIFE_SUPPORT),
            Event::BroughtOnline(LIFE_SUPPORT),
            Event::Offered(COOLING),
        ]
    );
}
