//! How fully a service runs, and what holds it back.

mod common;

use game::{Cause, Service, Status};

use common::{assign, operation, with_fabrication_online};

const FABRICATION: Service = Service::Fabrication;

#[test]
fn an_unstaffed_service_does_nothing_and_blames_crew() {
    let station = with_fabrication_online();

    let fabrication = operation(&station, FABRICATION);
    assert_eq!(fabrication.efficiency, 0.0);
    assert_eq!(fabrication.cause, Some(Cause::Crew));
    assert_eq!(fabrication.status, Status::BadlyShort);
    assert_eq!(station.view().materials.rate, 0.0);
}

#[test]
fn efficiency_and_the_materials_rate_rise_with_each_crew_member() {
    let mut station = with_fabrication_online();
    let needed = station.view().service(FABRICATION).unwrap().crew_needed;
    let mut before = (0.0, 0.0);

    for _ in 0..needed.min(station.view().crew.headcount) {
        assign(&mut station, FABRICATION, 1).unwrap();
        let after = (
            operation(&station, FABRICATION).efficiency,
            station.view().materials.rate,
        );
        assert!(after.0 > before.0);
        assert!(after.1 > before.1);
        before = after;
    }
}

#[test]
fn the_first_crew_are_enough_to_run_fabrication_fully() {
    let mut station = with_fabrication_online();

    assign(&mut station, FABRICATION, 10).unwrap();

    let fabrication = operation(&station, FABRICATION);
    assert_eq!(fabrication.efficiency, 1.0);
    assert_eq!(fabrication.cause, None);
    assert_eq!(fabrication.status, Status::Healthy);
}

#[test]
fn status_is_strained_from_half_efficiency_and_badly_short_below_it() {
    let mut station = with_fabrication_online();

    loop {
        let fabrication = operation(&station, FABRICATION);
        let expected = match fabrication.efficiency {
            1.0 => Status::Healthy,
            0.5..1.0 => Status::Strained,
            _ => Status::BadlyShort,
        };
        assert_eq!(fabrication.status, expected);

        if assign(&mut station, FABRICATION, 1).is_err() {
            break;
        }
    }
}

#[test]
fn a_service_short_on_crew_still_draws_full_power() {
    let mut station = with_fabrication_online();
    let needed = station.view().service(FABRICATION).unwrap().power_needed;

    assert_eq!(operation(&station, FABRICATION).power_drawn, needed);
    assert_eq!(station.view().power.wanted, needed);

    assign(&mut station, FABRICATION, 1).unwrap();

    assert_eq!(operation(&station, FABRICATION).power_drawn, needed);
    assert_eq!(station.view().power.wanted, needed);
}
