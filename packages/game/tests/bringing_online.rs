//! Bringing a service online.

mod common;

use game::{Refusal, Service, ServiceCondition};

use common::{bring_online, new_station, with_fabrication_online};

#[test]
fn bringing_fabrication_online_is_free() {
    let mut station = new_station();
    let before = station.view();

    bring_online(&mut station, Service::Fabrication).unwrap();

    let after = station.view();
    let fabrication = after.service(Service::Fabrication).unwrap();
    assert!(matches!(fabrication.condition, ServiceCondition::Online(_)));
    assert_eq!(after.materials.stock, before.materials.stock);
}

#[test]
fn a_service_cannot_be_brought_online_twice() {
    let mut station = with_fabrication_online();
    let before = station.view();

    let refusal = bring_online(&mut station, Service::Fabrication).unwrap_err();

    assert_eq!(refusal, Refusal::AlreadyOnline);
    assert_eq!(station.view(), before);
}

#[test]
fn a_service_cannot_be_brought_online_before_it_is_offered() {
    let mut station = new_station();
    let before = station.view();

    let refusal = bring_online(&mut station, Service::Cooling).unwrap_err();

    assert_eq!(refusal, Refusal::NotOffered);
    assert_eq!(station.view(), before);
}
