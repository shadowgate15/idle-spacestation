//! Spending Materials to make a part of the station do more.

mod common;

use std::time::Duration;

use game::{Gain, Part, Refusal, Resource, Service, Station};

use common::{
    assert_close, assign, crew_needed, level, limit_power, new_station, next_upgrade, operation,
    save_up_for, settle, upgrade, with_everything_online, with_fabrication_online, with_materials,
    SERVICES,
};

const FABRICATION: Service = Service::Fabrication;
const PARTS: [Part; 2] = [Part::Reactor, Part::Service(FABRICATION)];

fn with_fabrication_running() -> Station {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    station
}

/// What an upgrade costs in Materials, its only cost for now.
fn cost(station: &Station, part: Part) -> f64 {
    let cost = next_upgrade(station, part).cost;
    assert_eq!(cost.len(), 1);
    assert_eq!(cost[0].resource, Resource::Materials);
    cost[0].amount
}

#[test]
fn an_upgrade_takes_its_cost_and_applies_at_once() {
    for part in PARTS {
        let mut station = with_fabrication_running();
        save_up_for(&mut station, part);
        let cost = cost(&station, part);
        let before = level(&station, part);
        let stock = station.view().materials.stock;

        upgrade(&mut station, part).unwrap();

        assert!(cost > 0.0);
        assert_eq!(station.view().materials.stock, stock - cost);
        assert_eq!(level(&station, part), before + 1);
    }
}

#[test]
fn an_unaffordable_upgrade_is_refused_and_says_how_much_is_missing() {
    for part in PARTS {
        let mut station = with_fabrication_running();
        let before = station.view();
        let missing = next_upgrade(&station, part).missing;

        assert_eq!(upgrade(&mut station, part), Err(Refusal::Unaffordable));

        assert_eq!(station.view(), before);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].resource, Resource::Materials);
        assert_close(
            missing[0].amount,
            cost(&station, part) - before.materials.stock,
        );
    }
}

#[test]
fn only_an_online_service_can_be_upgraded() {
    let mut station = new_station();
    let before = station.view();

    let offered = upgrade(&mut station, Part::Service(FABRICATION));
    let not_offered = upgrade(&mut station, Part::Service(Service::Cooling));

    assert_eq!(offered, Err(Refusal::NotOnline));
    assert_eq!(not_offered, Err(Refusal::NotOffered));
    assert_eq!(station.view(), before);
}

#[test]
fn a_fabrication_upgrade_adds_the_needs_it_showed() {
    let part = Part::Service(FABRICATION);
    let mut station = with_fabrication_running();
    save_up_for(&mut station, part);
    let added = next_upgrade(&station, part).added_needs;
    let before = station.view().service(FABRICATION).unwrap().clone();

    upgrade(&mut station, part).unwrap();

    let after = station.view().service(FABRICATION).unwrap().clone();
    assert!(added.power > 0.0);
    assert!(added.crew > 0);
    assert_close(after.power_needed, before.power_needed + added.power);
    assert_eq!(after.crew_needed, before.crew_needed + added.crew);
}

#[test]
fn a_fabrication_upgrade_adds_the_rate_it_showed_at_full_efficiency() {
    let part = Part::Service(FABRICATION);
    let mut station = with_fabrication_running();
    save_up_for(&mut station, part);
    let Gain::Fabrication { rate: gain } = next_upgrade(&station, part).gain else {
        panic!("a fabrication upgrade should raise fabrication's rate");
    };
    let full_rate = |station: &Station| {
        station.view().materials.rate / operation(station, FABRICATION).efficiency
    };
    let before = full_rate(&station);

    upgrade(&mut station, part).unwrap();

    assert!(gain > 0.0);
    assert_close(full_rate(&station), before + gain);
}

#[test]
fn a_reactor_upgrade_raises_its_capacity_and_more_slowly_its_minimum_output() {
    let mut station = with_fabrication_running();

    for _ in 0..5 {
        save_up_for(&mut station, Part::Reactor);
        settle(&mut station);
        let shown = next_upgrade(&station, Part::Reactor);
        let Gain::Reactor {
            capacity,
            minimum_output,
            ..
        } = shown.gain
        else {
            panic!("a reactor upgrade should raise the reactor's output");
        };
        let before = station.view().reactor;

        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);

        let after = station.view().reactor;
        assert_close(after.capacity, before.capacity + capacity);
        // Without cooling the reactor gives its minimum output.
        assert_close(after.output, before.output + minimum_output);
        assert!(minimum_output > 0.0);
        assert!(after.capacity / before.capacity > after.output / before.output);
        assert!(shown.added_needs.cooling > 0.0);
        assert_eq!(shown.added_needs.crew, 0);
    }
}

#[test]
fn costs_rise_faster_than_output() {
    let mut station = with_fabrication_running();
    let measure = |station: &Station| {
        let fabrication = operation(station, FABRICATION);
        (
            cost(station, Part::Service(FABRICATION)),
            station.view().materials.rate / fabrication.efficiency,
            cost(station, Part::Reactor),
            station.view().reactor.capacity,
        )
    };

    for _ in 0..5 {
        for part in PARTS {
            save_up_for(&mut station, part);
        }
        let before = measure(&station);
        for part in PARTS {
            save_up_for(&mut station, part);
            upgrade(&mut station, part).unwrap();
        }
        let after = measure(&station);

        assert!(after.0 / before.0 > after.1 / before.1);
        assert!(after.2 / before.2 > after.3 / before.3);
    }
}

#[test]
fn very_large_values_stay_finite_and_keep_growing() {
    let mut station = with_materials(&with_fabrication_running(), 1e40);
    let figures = |station: &Station| {
        let view = station.view();
        let fabrication = view.service(FABRICATION).unwrap();
        [
            view.materials.rate,
            view.reactor.capacity,
            view.reactor.output,
            view.power.wanted,
            fabrication.power_needed,
            fabrication.crew_needed as f64,
            cost(station, Part::Reactor),
            cost(station, Part::Service(FABRICATION)),
        ]
    };

    let mut before = figures(&station);
    for _ in 0..100 {
        for _ in 0..1_000 {
            for part in PARTS {
                upgrade(&mut station, part).unwrap();
            }
        }
        settle(&mut station);
        let after = figures(&station);
        for (after, before) in after.into_iter().zip(before) {
            assert!(after.is_finite());
            assert!(after > before, "{after} is not above {before}");
        }
        before = after;
    }

    // The stockpile still grows once it is worth about as much as an upgrade.
    let stock = cost(&station, Part::Reactor);
    let mut station = with_materials(&station, stock);
    station.advance(Duration::from_secs(60));
    assert!(station.view().materials.stock.is_finite());
    assert!(station.view().materials.stock > stock);
}

/// A station with one service at this level and this many crew there, with power and room to spare
/// unless that service is the one that makes the room.
fn with_crew_at(service: Service, level: u64, crew: u64) -> Station {
    let mut save: serde_json::Value =
        serde_json::from_str(&with_everything_online().save()).unwrap();
    let station = &mut save["station"];
    station["reactor"]["level"] = 100_000.into();
    station["materials"] = 1e12.into();
    station["headcount"] = 300.into();
    station["services"]["LifeSupport"]["Online"]["level"] = 100.into();
    station["services"]["LifeSupport"]["Online"]["crew"] = 100.into();
    let online = &mut station["services"][format!("{service:?}")]["Online"];
    online["level"] = level.into();
    online["crew"] = crew.into();
    Station::load(&save.to_string()).unwrap()
}

/// How much a service gives the station: Materials made, reactor output or room.
fn provided(station: &Station, service: Service) -> f64 {
    let view = station.view();
    match service {
        Service::Fabrication => view.materials.rate,
        Service::Cooling => view.reactor.output,
        Service::LifeSupport => view.crew.room,
        Service::Construction => panic!("it can't be upgraded"),
    }
}

#[test]
fn an_upgrade_never_leaves_a_service_giving_less_with_the_crew_it_has() {
    for service in SERVICES {
        for level in (1..=12).chain([25, 60]) {
            let needed = crew_needed(&with_crew_at(service, level, 0), service);
            for crew in 0..=needed {
                for power_limit in [100, 50] {
                    let mut station = with_crew_at(service, level, crew);
                    limit_power(&mut station, service, power_limit).unwrap();
                    settle(&mut station);
                    let before = provided(&station, service);

                    upgrade(&mut station, Part::Service(service)).unwrap();
                    settle(&mut station);

                    let after = provided(&station, service);
                    assert_eq!(operation(&station, service).crew, crew);
                    assert!(
                        after >= before * (1.0 - 1e-9),
                        "{service:?} fell from {before} to {after} after level {level} with \
                         {crew} of {needed} crew and {power_limit}% power"
                    );
                }
            }
        }
    }
}
