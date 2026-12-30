//! What the player finds when the station first wakes.

use game::{Service, ServiceCondition, Station};

#[test]
fn a_new_station_is_nearly_dark() {
    let view = Station::new("Long Patience").view();

    assert_eq!(view.name, "Long Patience");
    assert_eq!(view.crew.headcount, 2);
    assert_eq!(view.crew.unassigned, 2);
    assert!(view.materials.stock > 0.0);
    assert_eq!(view.materials.rate, 0.0);
    assert!(view.reactor.output > 0.0);
    assert!(view.reactor.output < view.reactor.capacity);
    assert_eq!(view.power.wanted, 0.0);
}

#[test]
fn a_new_station_offers_only_fabrication() {
    let view = Station::new("Long Patience").view();

    let offered: Vec<Service> = view.services.iter().map(|s| s.service).collect();
    assert_eq!(offered, [Service::Fabrication]);
    assert_eq!(view.services[0].condition, ServiceCondition::Offered);
}

#[test]
fn fabrication_shows_its_needs_before_it_is_online() {
    let view = Station::new("Long Patience").view();

    let fabrication = view.service(Service::Fabrication).unwrap();
    assert!(fabrication.power_needed > 0.0);
    assert!(fabrication.crew_needed > 0);
}
