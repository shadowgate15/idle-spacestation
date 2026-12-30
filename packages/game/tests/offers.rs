//! When each service comes within the station's reach.

mod common;

use std::time::Duration;

use game::{Part, Service, ServiceCondition, Station};

use common::{assign, bring_online, save_up_for, upgrade, with_fabrication_online};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;

const A_DAY: Duration = Duration::from_secs(86_400);

/// The services offered so far, in the order the player sees them.
fn offered(station: &Station) -> Vec<Service> {
    let services = station.view().services;
    services.into_iter().map(|view| view.service).collect()
}

/// The first two crew run fabrication until its first upgrade is affordable.
fn before_the_first_upgrade() -> Station {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 2).unwrap();
    save_up_for(&mut station, Part::Service(FABRICATION));
    station
}

#[test]
fn life_support_is_offered_when_crew_run_short_and_cooling_when_running_it_takes_too_much_power() {
    let mut station = before_the_first_upgrade();
    assert_eq!(offered(&station), [FABRICATION]);

    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();

    let view = station.view();
    assert!(view.service(FABRICATION).unwrap().crew_needed > view.crew.headcount);
    assert_eq!(view.power.shortfall, 0.0);
    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT]);
    let life_support = view.service(LIFE_SUPPORT).unwrap();
    assert_eq!(life_support.condition, ServiceCondition::Offered);
    assert!(life_support.power_needed > 0.0);
    assert!(life_support.crew_needed > 0);

    bring_online(&mut station, LIFE_SUPPORT).unwrap();

    assert!(station.view().power.shortfall > 0.0);
    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT, COOLING]);
}

#[test]
fn growth_that_calls_for_both_services_at_once_brings_one_offer_at_a_time() {
    // Reached by way of an edited save, because play brings the two needs apart.
    let mut save: serde_json::Value =
        serde_json::from_str(&before_the_first_upgrade().save()).unwrap();
    save["station"]["services"]["Fabrication"]["Online"]["level"] = 3.into();
    let mut station = Station::load(&save.to_string()).unwrap();
    let view = station.view();
    assert!(view.service(FABRICATION).unwrap().crew_needed > view.crew.headcount);
    assert!(view.power.shortfall > 0.0);
    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT]);

    bring_online(&mut station, LIFE_SUPPORT).unwrap();

    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT, COOLING]);
}

#[test]
fn time_away_never_brings_an_offer_by_itself() {
    let mut station = before_the_first_upgrade();
    station.advance(A_DAY);
    assert_eq!(offered(&station), [FABRICATION]);

    // It can now afford many upgrades, but the first is still enough to be offered life support.
    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT]);
    station.advance(A_DAY);

    assert_eq!(offered(&station), [FABRICATION, LIFE_SUPPORT]);
}

/// An exact time, unlike in other tests, because a short opening is what the order is for.
#[test]
fn prompt_play_brings_life_support_within_half_a_minute() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 2).unwrap();

    station.advance(Duration::from_secs(30));
    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();

    assert!(offered(&station).contains(&LIFE_SUPPORT));
}
