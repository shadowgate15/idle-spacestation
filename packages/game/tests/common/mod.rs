//! Ways for tests to play the game.

// Each test file compiles its own copy and uses only some of it.
#![allow(dead_code)]

use game::{Action, Operation, Refusal, Service, ServiceCondition, Station};

pub fn new_station() -> Station {
    Station::new("Long Patience")
}

pub fn with_fabrication_online() -> Station {
    let mut station = new_station();
    bring_online(&mut station, Service::Fabrication).unwrap();
    station
}

pub fn bring_online(station: &mut Station, service: Service) -> Result<(), Refusal> {
    station.apply(Action::BringOnline { service })
}

pub fn assign(station: &mut Station, service: Service, count: u64) -> Result<(), Refusal> {
    station.apply(Action::AssignCrew { service, count })
}

pub fn remove(station: &mut Station, service: Service, count: u64) -> Result<(), Refusal> {
    station.apply(Action::RemoveCrew { service, count })
}

/// How an online service is running.
pub fn operation(station: &Station, service: Service) -> Operation {
    match &station.view().service(service).unwrap().condition {
        ServiceCondition::Online(operation) => operation.clone(),
        ServiceCondition::Offered => panic!("{} is not online", service.name()),
    }
}
