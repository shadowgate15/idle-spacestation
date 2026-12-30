//! Sharing power when there isn't enough for every service.

mod common;

use std::time::Duration;

use game::{Cause, Part, Service, ServiceCondition, Station, Status};

use common::{
    assign, new_station, operation, remove, save_up_for, settle, upgrade, with_cooling_online,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;

/// Services want more than the reactor can give, though cooling is fully staffed.
fn in_a_shortage() -> Station {
    let mut station = with_cooling_online();
    remove(&mut station, FABRICATION, 1).unwrap();
    assign(&mut station, COOLING, 1).unwrap();
    settle(&mut station);
    while station.view().power.shortfall == 0.0 {
        save_up_for(&mut station, Part::Service(FABRICATION));
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
        settle(&mut station);
    }
    station
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "{actual} is not {expected}"
    );
}

/// How well an online service's needs for power and crew are met, from what the player can see.
fn needs_met(station: &Station, service: Service) -> (f64, f64) {
    let view = station.view();
    let service_view = view.service(service).unwrap();
    let running = operation(station, service);
    (
        running.power_drawn / service_view.power_needed,
        running.crew as f64 / service_view.crew_needed as f64,
    )
}

#[test]
fn power_shows_what_is_spare_or_short() {
    let spare = new_station().view().power;
    assert!(spare.generated > 0.0);
    assert_eq!(spare.spare, spare.generated);
    assert_eq!(spare.shortfall, 0.0);

    let station = in_a_shortage();
    let short = station.view().power;
    assert_eq!(short.generated, station.view().reactor.output);
    assert!(short.shortfall > 0.0);
    assert_close(short.generated + short.shortfall, short.wanted);
    assert_eq!(short.spare, 0.0);
}

#[test]
fn in_a_shortage_every_service_gets_the_same_share_of_what_it_asked_for() {
    let station = in_a_shortage();

    let (cooling, _) = needs_met(&station, COOLING);
    let (fabrication, _) = needs_met(&station, FABRICATION);

    assert!(fabrication < 1.0);
    assert_close(cooling, fabrication);
    let drawn =
        operation(&station, COOLING).power_drawn + operation(&station, FABRICATION).power_drawn;
    assert_close(drawn, station.view().power.generated);
}

#[test]
fn a_fully_staffed_service_in_a_shortage_blames_power() {
    let station = in_a_shortage();

    let cooling = operation(&station, COOLING);

    assert_eq!(cooling.cause, Some(Cause::Power));
    assert_ne!(cooling.status, Status::Healthy);
    let (power_met, _) = needs_met(&station, COOLING);
    assert_close(cooling.efficiency, power_met);
}

#[test]
fn the_station_settles_in_a_shortage_and_recovers_once_it_is_resolved() {
    let mut station = in_a_shortage();
    let reduced = station.view();
    assert!(reduced.power.generated > 0.0);

    // It holds steady rather than spiralling down.
    settle(&mut station);
    assert_close(station.view().power.generated, reduced.power.generated);
    assert!(operation(&station, COOLING).efficiency > 0.0);
    assert!(operation(&station, COOLING).efficiency < 1.0);

    while station.view().power.shortfall > 0.0 {
        save_up_for(&mut station, Part::Reactor);
        upgrade(&mut station, Part::Reactor).unwrap();
        settle(&mut station);
    }

    let cooling = operation(&station, COOLING);
    assert_eq!(cooling.efficiency, 1.0);
    assert_eq!(cooling.cause, None);
    assert_eq!(cooling.status, Status::Healthy);
}

#[test]
fn staffing_cooling_lifts_the_station_out_of_a_deep_shortage() {
    let mut station = with_cooling_online();
    assert!(station.view().power.shortfall > 0.0);
    assert_eq!(operation(&station, COOLING).efficiency, 0.0);

    remove(&mut station, FABRICATION, 1).unwrap();
    assign(&mut station, COOLING, 1).unwrap();
    settle(&mut station);

    assert_eq!(station.view().power.shortfall, 0.0);
    assert_eq!(operation(&station, COOLING).efficiency, 1.0);
}

/// Plays through many mixes of levels and crew, looking at the station as output moves. Along
/// the way needs are met equally, nearly equally and very unequally.
#[test]
fn a_service_names_its_worst_met_need_or_both_when_they_are_about_equal() {
    let mut station = with_cooling_online();
    let (mut power, mut crew, mut both) = (0, 0, 0);

    for part in [FABRICATION, COOLING, FABRICATION, COOLING]
        .map(Part::Service)
        .into_iter()
        .flat_map(|part| [part, Part::Reactor])
    {
        for (cooling_crew, fabrication_crew) in [(2, 0), (0, 2), (1, 1)] {
            for service in [COOLING, FABRICATION] {
                _ = remove(&mut station, service, 10);
            }
            _ = assign(&mut station, COOLING, cooling_crew);
            _ = assign(&mut station, FABRICATION, fabrication_crew);
            for _ in 0..30 {
                station.advance(Duration::from_millis(100));
                for view in &station.view().services {
                    let ServiceCondition::Online(running) = &view.condition else {
                        continue;
                    };
                    let (power_met, crew_met) = needs_met(&station, view.service);
                    let gap = power_met - crew_met;
                    if power_met >= 1.0 && crew_met >= 1.0 {
                        assert_eq!(running.cause, None);
                    } else if power_met >= 1.0 {
                        assert_eq!(running.cause, Some(Cause::Crew));
                    } else if crew_met >= 1.0 {
                        assert_eq!(running.cause, Some(Cause::Power));
                    } else if gap.abs() < 0.001 {
                        assert_eq!(running.cause, Some(Cause::PowerAndCrew));
                        both += 1;
                    } else if gap < -0.02 {
                        assert_eq!(running.cause, Some(Cause::Power));
                        power += 1;
                    } else if gap > 0.02 {
                        assert_eq!(running.cause, Some(Cause::Crew));
                        crew += 1;
                    }
                }
            }
        }
        save_up_for(&mut station, part);
        upgrade(&mut station, part).unwrap();
    }

    assert!(power > 0 && crew > 0 && both > 0);
}
