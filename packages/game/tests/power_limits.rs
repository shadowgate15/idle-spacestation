//! Holding back the power a service may draw.

mod common;

use game::{Cause, Part, PowerLimit, Refusal, Service, Status};

use common::{
    assign, in_a_shortage, limit_power, new_station, operation, save_up_for, settle, upgrade,
    with_fabrication_online,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{actual} is not {expected}"
    );
}

#[test]
fn a_limit_is_a_step_of_ten_percent_up_to_all_of_the_need() {
    let allowed: Vec<u8> = (0..=u8::MAX)
        .filter(|&percent| PowerLimit::from_percent(percent).is_some())
        .collect();

    assert_eq!(allowed, [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100]);
}

#[test]
fn a_service_starts_without_being_held_back_and_draws_what_its_limit_allows() {
    let mut station = with_fabrication_online();
    let needed = station.view().service(FABRICATION).unwrap().power_needed;
    assert_eq!(operation(&station, FABRICATION).power_limit.percent(), 100);
    assert_eq!(operation(&station, FABRICATION).power_drawn, needed);

    for (percent, drawn) in [(50, needed / 2.0), (0, 0.0), (100, needed)] {
        limit_power(&mut station, FABRICATION, percent).unwrap();

        let fabrication = operation(&station, FABRICATION);
        assert_eq!(fabrication.power_limit.percent(), percent);
        assert_close(fabrication.power_drawn, drawn);
        assert_close(station.view().power.wanted, drawn);
        // What it would take to run fully is the same.
        assert_eq!(
            station.view().service(FABRICATION).unwrap().power_needed,
            needed
        );
    }
}

#[test]
fn only_an_online_service_can_be_limited() {
    let mut new = new_station();
    let before = new.view();
    assert_eq!(
        limit_power(&mut new, FABRICATION, 50),
        Err(Refusal::NotOnline)
    );
    assert_eq!(limit_power(&mut new, COOLING, 50), Err(Refusal::NotOffered));
    assert_eq!(new.view(), before);
}

#[test]
fn without_a_shortage_a_limited_service_blames_the_limit() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    let full_rate = station.view().materials.rate;

    limit_power(&mut station, FABRICATION, 70).unwrap();

    let fabrication = operation(&station, FABRICATION);
    assert_eq!(station.view().power.shortfall, 0.0);
    assert_close(fabrication.efficiency, 0.7);
    assert_eq!(fabrication.cause, Some(Cause::PowerLimit));
    assert_eq!(fabrication.status, Status::Strained);
    assert_close(station.view().materials.rate, full_rate * 0.7);

    limit_power(&mut station, FABRICATION, 100).unwrap();
    assert_eq!(operation(&station, FABRICATION).cause, None);
}

#[test]
fn in_a_shortage_low_power_is_blamed_on_whichever_of_limit_and_shortage_holds_back_more() {
    let station = in_a_shortage();
    let (mut limit_blamed, mut shortage_blamed) = (0, 0);

    for percent in (10..=100).step_by(10) {
        let mut station = station.clone();
        limit_power(&mut station, COOLING, percent).unwrap();

        let power = station.view().power;
        // Every service gets this much of what it asks for.
        let share = (power.generated / power.wanted).min(1.0);
        let limit = f64::from(percent) / 100.0;
        let cooling = operation(&station, COOLING);
        assert_close(cooling.efficiency, limit * share);
        if limit < share {
            assert_eq!(cooling.cause, Some(Cause::PowerLimit), "at {percent}%");
            limit_blamed += 1;
        } else {
            assert_eq!(cooling.cause, Some(Cause::Power), "at {percent}%");
            shortage_blamed += 1;
        }
    }

    assert!(limit_blamed > 0 && shortage_blamed > 0);
}

#[test]
fn a_limit_is_blamed_with_or_instead_of_a_shortage_of_crew() {
    let mut station = with_fabrication_online();
    let needed = station.view().service(FABRICATION).unwrap().crew_needed;
    assign(&mut station, FABRICATION, needed / 2).unwrap();
    assert_eq!(operation(&station, FABRICATION).efficiency, 0.5);

    for (percent, cause) in [
        (40, Cause::PowerLimit),
        (50, Cause::PowerLimitAndCrew),
        (60, Cause::Crew),
    ] {
        limit_power(&mut station, FABRICATION, percent).unwrap();
        assert_eq!(operation(&station, FABRICATION).cause, Some(cause));
    }
}

#[test]
fn trimming_an_understaffed_service_saves_power_and_costs_it_nothing() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 1).unwrap();
    let before = station.view();

    limit_power(&mut station, FABRICATION, 50).unwrap();

    let after = station.view();
    assert_eq!(after.materials.rate, before.materials.rate);
    assert!(after.power.spare > before.power.spare);
}

#[test]
fn limiting_one_service_lets_another_recover() {
    let mut station = in_a_shortage();
    let before = operation(&station, COOLING);
    let output_before = station.view().power.generated;
    assert_eq!(before.cause, Some(Cause::Power));

    limit_power(&mut station, FABRICATION, 10).unwrap();
    // Its share of the power rises at once.
    assert!(operation(&station, COOLING).power_drawn > before.power_drawn);
    settle(&mut station);

    let cooling = operation(&station, COOLING);
    assert_eq!(cooling.efficiency, 1.0);
    assert_eq!(cooling.cause, None);
    assert!(station.view().power.generated > output_before);
}

#[test]
fn a_station_with_every_service_limited_to_nothing_recovers_when_limits_are_raised() {
    let mut station = in_a_shortage();
    let output_before = station.view().power.generated;
    for service in [COOLING, FABRICATION] {
        limit_power(&mut station, service, 0).unwrap();
    }
    settle(&mut station);

    let power = station.view().power;
    assert_eq!(power.wanted, 0.0);
    assert!(power.generated > 0.0);
    assert_eq!(power.spare, power.generated);

    limit_power(&mut station, COOLING, 100).unwrap();
    settle(&mut station);

    assert_eq!(operation(&station, COOLING).efficiency, 1.0);
    assert!(station.view().power.generated > output_before);
}

#[test]
fn an_upgrade_keeps_the_limit() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    limit_power(&mut station, FABRICATION, 30).unwrap();
    save_up_for(&mut station, Part::Service(FABRICATION));

    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();

    assert_eq!(operation(&station, FABRICATION).power_limit.percent(), 30);
}

#[test]
fn cooling_is_offered_even_when_limits_hide_the_need_for_it() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    limit_power(&mut station, FABRICATION, 10).unwrap();

    while station.view().service(COOLING).is_none() {
        let view = station.view();
        let needed = view.service(FABRICATION).unwrap().power_needed;
        assert!(needed <= view.reactor.output, "cooling should be offered");
        save_up_for(&mut station, Part::Service(FABRICATION));
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }

    assert_eq!(station.view().power.shortfall, 0.0);
}
