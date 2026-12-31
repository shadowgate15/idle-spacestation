//! Assigning and removing crew.

mod common;

use game::{Action, Refusal, Service};

use common::{
    assign, crew_needed, new_station, operation, remove, staff, with_fabrication_online,
    with_headcount, with_life_support_online, SERVICES,
};

const FABRICATION: Service = Service::Fabrication;

#[test]
fn a_service_starts_with_nobody_assigned() {
    let station = with_fabrication_online();

    assert_eq!(operation(&station, FABRICATION).crew, 0);
    assert_eq!(station.view().crew.unassigned, 2);
}

#[test]
fn assigned_crew_come_from_the_unassigned() {
    let mut station = with_fabrication_online();

    assign(&mut station, FABRICATION, 1).unwrap();

    assert_eq!(operation(&station, FABRICATION).crew, 1);
    assert_eq!(station.view().crew.unassigned, 1);
    assert_eq!(station.view().crew.headcount, 2);
}

#[test]
fn removed_crew_become_unassigned() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 1).unwrap();

    remove(&mut station, FABRICATION, 1).unwrap();

    assert_eq!(operation(&station, FABRICATION).crew, 0);
    assert_eq!(station.view().crew.unassigned, 2);
}

#[test]
fn a_large_step_assigns_only_as_many_as_are_needed_and_available() {
    let mut station = with_fabrication_online();

    assign(&mut station, FABRICATION, 10).unwrap();

    let view = station.view();
    let needed = view.service(FABRICATION).unwrap().crew_needed;
    let assigned = operation(&station, FABRICATION).crew;
    assert_eq!(assigned + view.crew.unassigned, view.crew.headcount);
    assert!(assigned == needed || view.crew.unassigned == 0);
    assert!(assigned <= needed);
}

#[test]
fn assigning_is_refused_once_nobody_more_can_be_placed() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    let before = station.view();

    let refusal = assign(&mut station, FABRICATION, 1).unwrap_err();

    let needed = before.service(FABRICATION).unwrap().crew_needed;
    let expected = if operation(&station, FABRICATION).crew == needed {
        Refusal::FullyStaffed
    } else {
        Refusal::NobodyUnassigned
    };
    assert_eq!(refusal, expected);
    assert_eq!(station.view(), before);
}

#[test]
fn removing_a_large_step_stops_at_nobody() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 1).unwrap();

    remove(&mut station, FABRICATION, 10).unwrap();

    assert_eq!(operation(&station, FABRICATION).crew, 0);
    assert_eq!(station.view().crew.unassigned, 2);
}

#[test]
fn removing_is_refused_when_nobody_is_assigned() {
    let mut station = with_fabrication_online();
    let before = station.view();

    assert_eq!(
        remove(&mut station, FABRICATION, 1),
        Err(Refusal::NobodyAssigned)
    );
    assert_eq!(station.view(), before);
}

#[test]
fn an_offline_service_takes_no_crew() {
    let mut station = new_station();
    let before = station.view();

    assert_eq!(
        assign(&mut station, FABRICATION, 1),
        Err(Refusal::NotOnline)
    );
    assert_eq!(
        remove(&mut station, FABRICATION, 1),
        Err(Refusal::NotOnline)
    );
    assert_eq!(station.view(), before);
}

#[test]
fn a_service_not_yet_offered_takes_no_crew() {
    let mut station = new_station();
    let before = station.view();

    let refusal = assign(&mut station, Service::Cooling, 1);

    assert_eq!(refusal, Err(Refusal::NotOffered));
    assert_eq!(station.view(), before);
}

#[test]
fn checking_an_action_reports_what_it_would_do_without_doing_it() {
    let station = with_fabrication_online();
    let before = station.view();
    let assign = Action::AssignCrew {
        service: FABRICATION,
        count: 1,
    };
    let remove = Action::RemoveCrew {
        service: FABRICATION,
        count: 1,
    };

    assert_eq!(station.check(assign), Ok(()));
    assert_eq!(station.check(remove), Err(Refusal::NobodyAssigned));
    assert_eq!(station.view(), before);
}

#[test]
fn filling_a_service_takes_what_it_needs_from_the_unassigned_and_from_nowhere_else() {
    let mut station = with_headcount(&with_life_support_online(), 50);
    for service in SERVICES {
        _ = remove(&mut station, service, u64::MAX);
    }
    for service in SERVICES {
        let before = station.view().crew.unassigned;

        assign(&mut station, service, u64::MAX).unwrap();

        let needed = crew_needed(&station, service);
        assert_eq!(operation(&station, service).crew, needed);
        assert_eq!(station.view().crew.unassigned, before - needed);
        assert_eq!(
            assign(&mut station, service, u64::MAX),
            Err(Refusal::FullyStaffed)
        );
    }

    let mut station = with_life_support_online();
    staff(&mut station, &[(FABRICATION, u64::MAX)]);
    assert_eq!(station.view().crew.unassigned, 0);
    assert_eq!(
        assign(&mut station, Service::LifeSupport, u64::MAX),
        Err(Refusal::NobodyUnassigned)
    );
}
