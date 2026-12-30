//! Letting the reactor rise above its minimum output.

mod common;

use std::time::Duration;

use game::{Part, ReactorCooling, Service, ServiceCondition};

use common::{
    assign, bring_online, operation, remove, save_up_for, settle, upgrade, with_cooling_offered,
    with_cooling_online, with_fabrication_online,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;

#[test]
fn cooling_is_offered_once_the_minimum_output_is_not_enough() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();

    for _ in 0..5 {
        let view = station.view();
        // Without cooling the reactor gives its minimum output.
        let enough = view.power.wanted <= view.reactor.output;
        assert_eq!(view.service(COOLING).is_none(), enough);
        save_up_for(&mut station, Part::Service(FABRICATION));
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }

    let cooling = station.view().service(COOLING).unwrap().clone();
    assert_eq!(cooling.condition, ServiceCondition::Offered);
    assert!(cooling.power_needed > 0.0);
    assert!(cooling.crew_needed > 0);
}

#[test]
fn cooling_stays_offered_when_the_minimum_output_is_enough_again() {
    let mut station = with_cooling_offered();

    while station.view().power.wanted > station.view().reactor.output {
        save_up_for(&mut station, Part::Reactor);
        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);
    }

    assert!(station.view().service(COOLING).is_some());
}

#[test]
fn bringing_cooling_online_is_free() {
    let mut station = with_cooling_offered();
    let before = station.view().materials.stock;

    bring_online(&mut station, COOLING).unwrap();

    assert_eq!(station.view().materials.stock, before);
}

#[test]
fn unstaffed_cooling_leaves_the_reactor_at_its_minimum_output() {
    let mut station = with_cooling_offered();
    settle(&mut station);
    let minimum = station.view().reactor.output;
    assert_eq!(station.view().reactor.cooling, ReactorCooling::Offline);

    bring_online(&mut station, COOLING).unwrap();
    settle(&mut station);

    let reactor = station.view().reactor;
    assert_eq!(reactor.output, minimum);
    assert_eq!(reactor.cooling, ReactorCooling::HoldingBack);
}

#[test]
fn working_cooling_raises_output_above_the_minimum_and_up_to_capacity() {
    let mut station = with_cooling_online();
    remove(&mut station, FABRICATION, 1).unwrap();
    let minimum = station.view().reactor.output;
    assign(&mut station, COOLING, 1).unwrap();
    settle(&mut station);

    let reactor = station.view().reactor;
    assert!(reactor.output > minimum);
    assert!(reactor.output <= reactor.capacity);
    assert_eq!(
        reactor.cooling == ReactorCooling::HoldingBack,
        reactor.output < reactor.capacity
    );

    // Far more cooling than the reactor can use never takes it past its capacity.
    for _ in 0..4 {
        save_up_for(&mut station, Part::Service(COOLING));
        upgrade(&mut station, Part::Service(COOLING)).unwrap();
        settle(&mut station);
        assert!(station.view().reactor.output <= reactor.capacity);
    }
}

#[test]
fn output_moves_to_its_new_level_over_about_a_second() {
    let mut station = with_cooling_online();
    remove(&mut station, FABRICATION, 1).unwrap();
    let start = station.view().reactor.output;

    assign(&mut station, COOLING, 1).unwrap();
    assert_eq!(station.view().reactor.output, start);

    let mut settled = station.clone();
    settle(&mut settled);
    let end = settled.view().reactor.output;
    let progress =
        |station: &game::Station| (station.view().reactor.output - start) / (end - start);

    station.advance(Duration::from_millis(200));
    assert!((0.05..0.8).contains(&progress(&station)));
    station.advance(Duration::from_millis(1_800));
    assert!(progress(&station) > 0.9);

    // It falls just as gradually.
    let mut falling = settled;
    remove(&mut falling, COOLING, 1).unwrap();
    assert_eq!(falling.view().reactor.output, end);
    falling.advance(Duration::from_millis(200));
    assert!((0.2..0.95).contains(&progress(&falling)));
    falling.advance(Duration::from_millis(1_800));
    assert!(progress(&falling) < 0.1);
}

#[test]
fn a_cooling_upgrade_adds_the_needs_it_showed() {
    let mut station = with_cooling_online();
    let part = Part::Service(COOLING);
    save_up_for(&mut station, part);
    let added = operation(&station, COOLING).upgrade.added_needs;
    let before = station.view().service(COOLING).unwrap().clone();

    upgrade(&mut station, part).unwrap();

    let after = station.view().service(COOLING).unwrap().clone();
    assert!(added.power > 0.0);
    assert!((after.power_needed - before.power_needed - added.power).abs() < 1e-9);
    assert_eq!(after.crew_needed, before.crew_needed + added.crew);
    assert_eq!(operation(&station, COOLING).level, 2);
}

#[test]
fn a_cooling_upgrade_lets_a_held_back_reactor_give_more() {
    let mut station = with_cooling_online();
    remove(&mut station, FABRICATION, 1).unwrap();
    assign(&mut station, COOLING, 1).unwrap();
    settle(&mut station);
    // A larger reactor than cooling can keep up with.
    while station.view().reactor.cooling != ReactorCooling::HoldingBack {
        save_up_for(&mut station, Part::Reactor);
        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);
    }
    save_up_for(&mut station, Part::Service(COOLING));
    settle(&mut station);
    let before = station.view().reactor.output;

    upgrade(&mut station, Part::Service(COOLING)).unwrap();
    remove(&mut station, FABRICATION, 10).unwrap();
    assign(&mut station, COOLING, 10).unwrap();
    settle(&mut station);

    assert!(station.view().reactor.output > before);
}
