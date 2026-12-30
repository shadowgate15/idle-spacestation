//! Ways for tests to play the game.

// Each test file compiles its own copy and uses only some of it.
#![allow(dead_code)]

use std::time::Duration;

use game::{
    Action, Operation, Part, PowerLimit, ReactorCooling, Refusal, Service, ServiceCondition,
    Station, UpgradeView,
};

pub const SERVICES: [Service; 3] = [Service::Fabrication, Service::Cooling, Service::LifeSupport];

/// Asserts that two amounts are the same but for rounding.
pub fn assert_close(actual: f64, expected: f64) {
    let tolerance = 1e-9 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() < tolerance,
        "{actual} is not {expected}"
    );
}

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

/// The same station with a different stockpile, by way of an edited save. It reaches amounts that
/// would take too long to play to.
pub fn with_materials(station: &Station, materials: f64) -> Station {
    with_saved(station, "materials", materials.into())
}

/// The same station with more crew aboard, by way of an edited save.
pub fn with_headcount(station: &Station, headcount: u64) -> Station {
    with_saved(station, "headcount", headcount.into())
}

fn with_saved(station: &Station, field: &str, value: serde_json::Value) -> Station {
    let mut save: serde_json::Value = serde_json::from_str(&station.save()).unwrap();
    save["station"][field] = value;
    Station::load(&save.to_string()).unwrap()
}

/// The same station with one service at another level and nobody working there, by way of an edited
/// save. It shows what falling behind on that service costs, with everything else the same.
pub fn with_service_at(station: &Station, service: Service, level: u64) -> Station {
    let mut save: serde_json::Value = serde_json::from_str(&station.save()).unwrap();
    let online = &mut save["station"]["services"][format!("{service:?}")]["Online"];
    online["level"] = level.into();
    online["crew"] = 0.into();
    Station::load(&save.to_string()).unwrap()
}

/// How an online service is running.
pub fn operation(station: &Station, service: Service) -> Operation {
    match &station.view().service(service).unwrap().condition {
        ServiceCondition::Online(operation) => operation.clone(),
        ServiceCondition::Offered => panic!("{} is not online", service.name()),
    }
}

pub fn upgrade(station: &mut Station, part: Part) -> Result<(), Refusal> {
    station.apply(Action::Upgrade { part })
}

/// The level of the reactor or an online service.
pub fn level(station: &Station, part: Part) -> u64 {
    match part {
        Part::Reactor => station.view().reactor.level,
        Part::Service(service) => operation(station, service).level,
    }
}

/// The next upgrade on offer for the reactor or an online service.
pub fn next_upgrade(station: &Station, part: Part) -> UpgradeView {
    match part {
        Part::Reactor => station.view().reactor.upgrade,
        Part::Service(service) => operation(station, service).upgrade,
    }
}

/// Waits until a part's upgrade is affordable. Something must be making Materials.
pub fn save_up_for(station: &mut Station, part: Part) {
    while !next_upgrade(station, part).missing.is_empty() {
        assert!(station.view().materials.rate > 0.0, "nothing to save");
        station.advance(Duration::from_secs(10));
    }
}

/// Long enough for the reactor's output, and everything that depends on it, to stop changing.
pub fn settle(station: &mut Station) {
    station.advance(Duration::from_secs(60));
}

/// Fabrication has grown until it needs more than the reactor gives without cooling.
pub fn with_cooling_offered() -> Station {
    let mut station = with_fabrication_online();
    assign(&mut station, Service::Fabrication, 10).unwrap();
    while station.view().service(Service::Cooling).is_none() {
        let part = Part::Service(Service::Fabrication);
        save_up_for(&mut station, part);
        upgrade(&mut station, part).unwrap();
    }
    station
}

/// Cooling is online with nobody assigned, and every other service is as it was.
pub fn with_cooling_online() -> Station {
    let mut station = with_cooling_offered();
    bring_online(&mut station, Service::Cooling).unwrap();
    settle(&mut station);
    station
}

/// Services want more than the reactor can give, though cooling is fully staffed. Cooling gets so
/// little that it holds the reactor back.
pub fn in_a_shortage() -> Station {
    // Cooling needs everyone aboard, so nobody is left to make the Materials.
    let mut station = with_materials(&with_cooling_online(), 1e6);
    _ = remove(&mut station, Service::Fabrication, u64::MAX);
    staff_fully(&mut station, Service::Cooling);
    settle(&mut station);
    while station.view().power.shortfall == 0.0
        || station.view().reactor.cooling != ReactorCooling::HoldingBack
    {
        upgrade(&mut station, Part::Service(Service::Fabrication)).unwrap();
        settle(&mut station);
    }
    station
}

pub fn limit_power(station: &mut Station, service: Service, percent: u8) -> Result<(), Refusal> {
    let limit = PowerLimit::from_percent(percent).unwrap();
    station.apply(Action::LimitPower { service, limit })
}

/// The crew a service needs to run fully.
pub fn crew_needed(station: &Station, service: Service) -> u64 {
    station.view().service(service).unwrap().crew_needed
}

/// Gives a service all the crew it needs, which must be aboard and unassigned.
pub fn staff_fully(station: &mut Station, service: Service) {
    let needed = crew_needed(station, service);
    assign(station, service, needed).unwrap();
    assert_eq!(operation(station, service).crew, needed, "too few crew");
}

/// Only fabrication is online, with half the crew it needs and all of the power.
pub fn with_fabrication_half_staffed() -> Station {
    let mut station = with_materials(&with_fabrication_online(), 1e6);
    while !crew_needed(&station, Service::Fabrication).is_multiple_of(2) {
        upgrade(&mut station, Part::Service(Service::Fabrication)).unwrap();
    }
    let half = crew_needed(&station, Service::Fabrication) / 2;
    assign(&mut station, Service::Fabrication, half).unwrap();
    assert_eq!(operation(&station, Service::Fabrication).efficiency, 0.5);
    station
}

/// Life support is online with nobody assigned, and every other service is as it was.
pub fn with_life_support_online() -> Station {
    let mut station = with_cooling_online();
    bring_online(&mut station, Service::LifeSupport).unwrap();
    settle(&mut station);
    station
}

/// Moves crew until exactly these many work at each service, or as many as can.
pub fn staff(station: &mut Station, crew: &[(Service, u64)]) {
    for service in station.view().services {
        _ = remove(station, service.service, u64::MAX);
    }
    for &(service, count) in crew {
        _ = assign(station, service, count);
    }
}

pub fn is_online(station: &Station, service: Service) -> bool {
    matches!(
        station.view().service(service).map(|view| &view.condition),
        Some(ServiceCondition::Online(_))
    )
}

/// All three services are online and running fully, with room for everyone aboard.
pub fn is_thriving(station: &Station) -> bool {
    SERVICES
        .into_iter()
        .all(|service| is_online(station, service) && operation(station, service).efficiency == 1.0)
        && station.view().crew.effectiveness == 1.0
}

/// Gives every service all the crew it needs, as far as there are crew, those who make room and
/// power first.
pub fn staff_all(station: &mut Station) {
    let needs_first = [Service::LifeSupport, Service::Cooling, Service::Fabrication];
    staff(station, &needs_first.map(|service| (service, u64::MAX)));
}

/// Staffs every service as crew arrive, until nobody else is needed or there is no more room.
fn await_crew(station: &mut Station) {
    loop {
        staff_all(station);
        let headcount = station.view().crew.headcount;
        settle(station);
        if is_thriving(station) || station.view().crew.headcount == headcount {
            return;
        }
    }
}

/// The station once these upgrades have been made for free and everyone they need who has room
/// has arrived.
pub fn at_its_best_after(station: &Station, upgrades: &[Part]) -> Station {
    let mut station = with_materials(station, 1e15);
    for &part in upgrades {
        upgrade(&mut station, part).unwrap();
    }
    await_crew(&mut station);
    station
}

/// What the station needs before fabrication can grow without running short, or `None` when it is
/// ready. It can be read off the screen after trying the upgrade.
pub fn needed_before_fabrication(station: &Station) -> Option<Part> {
    let tried = at_its_best_after(station, &[Part::Service(Service::Fabrication)]);
    let view = tried.view();
    if is_thriving(&tried) {
        None
    } else if view.power.shortfall == 0.0 {
        Some(Part::Service(Service::LifeSupport))
    } else if view.reactor.cooling == ReactorCooling::HoldingBack
        && at_its_best_after(station, &[]).view().reactor.cooling == ReactorCooling::HoldingBack
    {
        Some(Part::Service(Service::Cooling))
    } else {
        Some(Part::Reactor)
    }
}

/// Buys an upgrade as soon as it is affordable, and staffs what it needs.
pub fn grow(station: &mut Station, part: Part) {
    save_up_for(station, part);
    upgrade(station, part).unwrap();
    await_crew(station);
}

/// All three services are online and running fully, soon after the station woke.
pub fn with_everything_online() -> Station {
    let mut station = with_fabrication_online();
    assign(&mut station, Service::Fabrication, 2).unwrap();
    save_up_for(&mut station, Part::Service(Service::Fabrication));
    upgrade(&mut station, Part::Service(Service::Fabrication)).unwrap();
    bring_online(&mut station, Service::LifeSupport).unwrap();
    bring_online(&mut station, Service::Cooling).unwrap();
    await_crew(&mut station);
    assert!(is_thriving(&station));
    station
}

/// What a player who plays well upgrades next: fabrication, once the rest of the station is ready
/// for it.
pub fn best_next(station: &Station) -> Part {
    needed_before_fabrication(station).unwrap_or(Part::Service(Service::Fabrication))
}
