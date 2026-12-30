//! One figure for how well the whole station is doing.

mod common;

use game::{Service, Station, Status};

use common::{
    assign, new_station, operation, remove, with_cooling_offered, with_cooling_online,
    with_fabrication_online,
};

fn balance(station: &Station) -> f64 {
    station.view().balance.unwrap().level
}

#[test]
fn a_station_with_nothing_online_has_no_balance() {
    assert_eq!(new_station().view().balance, None);
}

#[test]
fn balance_is_full_when_the_only_online_service_has_all_it_needs() {
    let mut station = with_fabrication_online();
    assert_eq!(balance(&station), 0.0);

    assign(&mut station, Service::Fabrication, 10).unwrap();

    assert_eq!(balance(&station), 1.0);
}

#[test]
fn balance_is_the_average_efficiency_of_online_services() {
    let mut station = with_cooling_online();
    remove(&mut station, Service::Fabrication, 1).unwrap();
    let fabrication = operation(&station, Service::Fabrication).efficiency;
    let cooling = operation(&station, Service::Cooling).efficiency;
    assert!(fabrication > 0.0);
    assert_eq!(cooling, 0.0);

    assert_eq!(balance(&station), fabrication / 2.0);
}

#[test]
fn a_service_that_is_only_offered_does_not_count() {
    let station = with_cooling_offered();

    assert_eq!(
        balance(&station),
        operation(&station, Service::Fabrication).efficiency
    );
}

#[test]
fn balance_has_the_same_statuses_as_a_service() {
    let mut station = with_fabrication_online();
    let status = |station: &Station| station.view().balance.unwrap().status;
    assert_eq!(status(&station), Status::BadlyShort);

    assign(&mut station, Service::Fabrication, 1).unwrap();
    assert_eq!(
        status(&station),
        operation(&station, Service::Fabrication).status
    );

    assign(&mut station, Service::Fabrication, 10).unwrap();
    assert_eq!(status(&station), Status::Healthy);
}
