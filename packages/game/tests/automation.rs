//! Crew who are placed by the station rather than by the player.

mod common;

use std::time::Duration;

use game::{Action, AutomationView, Part, Refusal, Service, Station};

use common::{
    assign, crew_needed, level, new_station, operation, remove, settle, upgrade,
    with_everything_online, with_headcount, with_materials, SERVICES,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;

const A_MOMENT: Duration = Duration::from_secs(1);

/// The station has just reached its first full balance.
fn with_automation_offered() -> Station {
    let mut station = with_everything_online();
    station.advance(A_MOMENT);
    station
}

fn buy(station: &mut Station) -> Result<(), Refusal> {
    station.apply(Action::BuyAutomation)
}

#[test]
fn automation_is_offered_at_the_first_full_balance_and_not_before() {
    let mut station = with_materials(&new_station(), 1e6);
    assert_eq!(station.view().automation, None);
    assert_eq!(buy(&mut station), Err(Refusal::NotOffered));

    let station = with_automation_offered();

    assert!(matches!(
        station.view().automation,
        Some(AutomationView::Offered { .. })
    ));
    assert!(station.view().log[0].contains("I could arrange to keep it that way"));
}

#[test]
fn automation_costs_materials_and_is_on_once_bought() {
    let station = with_automation_offered();
    let price = |station: &Station| match station.view().automation {
        Some(AutomationView::Offered { cost, missing, .. }) => (cost[0].amount, missing),
        other => panic!("{other:?} is not an offer"),
    };
    let (cost, _) = price(&station);
    let mut poor = with_materials(&station, cost - 1.0);
    let before = poor.view();
    assert_eq!(price(&poor).1[0].amount, 1.0);
    assert_eq!(buy(&mut poor), Err(Refusal::Unaffordable));
    assert_eq!(poor.view(), before);

    let mut station = with_materials(&station, cost + 5.0);
    assert_eq!(price(&station).1, []);
    buy(&mut station).unwrap();

    let view = station.view();
    assert_eq!(view.materials.stock, 5.0);
    assert!(matches!(
        view.automation,
        Some(AutomationView::Bought { is_on: true, .. })
    ));
    assert!(view.log[0].contains("I now place the crew myself"));
    assert_eq!(buy(&mut station), Err(Refusal::AlreadyBought));
}

/// Automation is on in its starting order, with Materials for any upgrade.
fn automated() -> Station {
    let mut station = with_materials(&with_automation_offered(), 1e9);
    buy(&mut station).unwrap();
    station
}

fn switch(station: &mut Station, is_on: bool) -> Result<(), Refusal> {
    station.apply(Action::SwitchAutomation { is_on })
}

fn staff_earlier(station: &mut Station, service: Service) -> Result<(), Refusal> {
    station.apply(Action::StaffEarlier { service })
}

fn staff_later(station: &mut Station, service: Service) -> Result<(), Refusal> {
    station.apply(Action::StaffLater { service })
}

fn order(station: &Station) -> [Service; 3] {
    match station.view().automation {
        Some(AutomationView::Bought { order, .. }) => order,
        other => panic!("{other:?} has no order"),
    }
}

fn set_order(station: &mut Station, wanted: [Service; 3]) {
    for service in wanted.into_iter().rev() {
        while order(station)[0] != service {
            staff_earlier(station, service).unwrap();
        }
    }
    assert_eq!(order(station), wanted);
}

/// The crew at each service, in the order given.
fn crew_at(station: &Station, services: [Service; 3]) -> [u64; 3] {
    services.map(|service| operation(station, service).crew)
}

/// Every service before the first that is short has all it needs, and every one after it has nobody.
fn assert_follows_the_order(station: &Station) {
    let mut is_short = false;
    for service in order(station) {
        let (crew, needed) = (
            operation(station, service).crew,
            crew_needed(station, service),
        );
        assert!(crew <= needed);
        assert!(
            !is_short || crew == 0,
            "{} has crew before their turn",
            service.name()
        );
        is_short |= crew < needed;
    }
    assert!(!is_short || station.view().crew.unassigned == 0);
}

#[test]
fn life_support_is_staffed_first_and_fabrication_last_to_start_with() {
    let expected = [LIFE_SUPPORT, COOLING, FABRICATION];
    let Some(AutomationView::Offered { starting_order, .. }) =
        with_automation_offered().view().automation
    else {
        panic!("automation is not on offer");
    };

    assert_eq!(starting_order, expected);
    assert_eq!(order(&automated()), expected);
}

#[test]
fn buying_places_the_crew_at_once() {
    let mut station = with_materials(&with_automation_offered(), 1e9);
    for service in SERVICES {
        remove(&mut station, service, u64::MAX).unwrap();
    }

    buy(&mut station).unwrap();

    assert_follows_the_order(&station);
    assert!(operation(&station, LIFE_SUPPORT).crew > 0);
}

#[test]
fn an_upgrade_is_staffed_at_once_from_services_later_in_the_order() {
    let mut station = automated();
    assert_eq!(station.view().crew.unassigned, 0);
    let before = crew_at(&station, [LIFE_SUPPORT, COOLING, FABRICATION]);

    upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();

    let after = crew_at(&station, [LIFE_SUPPORT, COOLING, FABRICATION]);
    assert_eq!(after, [before[0] + 1, before[1], before[2] - 1]);
    assert_follows_the_order(&station);
}

#[test]
fn a_station_with_nobody_unassigned_keeps_growing_after_life_support_is_upgraded() {
    let mut station = automated();
    for _ in 0..5 {
        for part in [
            Part::Service(LIFE_SUPPORT),
            Part::Service(COOLING),
            Part::Reactor,
            Part::Service(FABRICATION),
        ] {
            upgrade(&mut station, part).unwrap();
        }
        settle(&mut station);
        while station.view().crew.unassigned > 0 {
            for part in [
                Part::Service(FABRICATION),
                Part::Reactor,
                Part::Service(COOLING),
            ] {
                upgrade(&mut station, part).unwrap();
            }
        }
        settle(&mut station);
        let headcount = station.view().crew.headcount;

        upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
        settle(&mut station);

        assert!(station.view().crew.headcount > headcount);
        assert_follows_the_order(&station);
    }
}

#[test]
fn arrivals_are_placed_at_once() {
    let mut station = automated();
    // Power to spare, so that life support runs fully and makes room.
    for _ in 0..3 {
        upgrade(&mut station, Part::Reactor).unwrap();
        upgrade(&mut station, Part::Service(COOLING)).unwrap();
    }
    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
    let headcount = station.view().crew.headcount;

    for _ in 0..600 {
        station.advance(Duration::from_millis(100));
        assert_follows_the_order(&station);
    }

    assert!(station.view().crew.headcount > headcount);
}

#[test]
fn crew_move_at_once_when_the_order_changes() {
    let mut station = automated();
    for _ in 0..3 {
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }

    staff_earlier(&mut station, FABRICATION).unwrap();
    assert_eq!(order(&station), [LIFE_SUPPORT, FABRICATION, COOLING]);
    assert_follows_the_order(&station);
    staff_later(&mut station, LIFE_SUPPORT).unwrap();
    assert_eq!(order(&station), [FABRICATION, LIFE_SUPPORT, COOLING]);
    assert_follows_the_order(&station);

    let before = station.view();
    assert_eq!(
        staff_earlier(&mut station, FABRICATION),
        Err(Refusal::AlreadyFirst)
    );
    assert_eq!(
        staff_later(&mut station, COOLING),
        Err(Refusal::AlreadyLast)
    );
    assert_eq!(station.view(), before);
}

#[test]
fn a_power_limit_does_not_affect_who_is_staffed() {
    let mut station = automated();
    let before = crew_at(&station, SERVICES);

    common::limit_power(&mut station, COOLING, 0).unwrap();
    settle(&mut station);

    assert_eq!(crew_at(&station, SERVICES), before);
}

#[test]
fn crew_cannot_be_placed_by_hand_while_it_is_on() {
    let mut station = automated();
    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    let before = station.view();

    for service in SERVICES {
        assert_eq!(
            assign(&mut station, service, 1),
            Err(Refusal::PlacedByAutomation)
        );
        assert_eq!(
            remove(&mut station, service, 1),
            Err(Refusal::PlacedByAutomation)
        );
    }
    assert_eq!(station.view(), before);

    switch(&mut station, false).unwrap();
    assert_eq!(
        crew_at(&station, SERVICES),
        SERVICES.map(|service| {
            match &before.service(service).unwrap().condition {
                game::ServiceCondition::Online(operation) => operation.crew,
                game::ServiceCondition::Offered => 0,
            }
        })
    );
    remove(&mut station, LIFE_SUPPORT, 1).unwrap();
    assign(&mut station, FABRICATION, 1).unwrap();
}

#[test]
fn nobody_is_moved_while_it_is_off_and_switching_on_is_free_and_places_everyone() {
    let mut station = automated();
    switch(&mut station, false).unwrap();
    remove(&mut station, LIFE_SUPPORT, u64::MAX).unwrap();
    let before = crew_at(&station, SERVICES);

    upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
    staff_earlier(&mut station, FABRICATION).unwrap();
    settle(&mut station);
    assert_eq!(crew_at(&station, SERVICES), before);

    let stock = station.view().materials.stock;
    switch(&mut station, true).unwrap();
    assert_eq!(station.view().materials.stock, stock);
    assert_follows_the_order(&station);
    assert!(operation(&station, LIFE_SUPPORT).crew > 0);
}

#[test]
fn it_cannot_be_switched_or_ordered_before_it_is_bought() {
    for (mut station, refusal) in [
        (new_station(), Refusal::NotOffered),
        (with_automation_offered(), Refusal::NotBought),
    ] {
        let before = station.view();
        assert_eq!(switch(&mut station, true), Err(refusal));
        assert_eq!(staff_earlier(&mut station, COOLING), Err(refusal));
        assert_eq!(staff_later(&mut station, COOLING), Err(refusal));
        assert_eq!(station.view(), before);
    }
}

#[test]
fn moving_crew_and_changing_the_order_are_not_logged() {
    let mut station = automated();
    let before = station.view().log;

    staff_earlier(&mut station, FABRICATION).unwrap();
    switch(&mut station, false).unwrap();
    switch(&mut station, true).unwrap();

    assert_eq!(station.view().log, before);
}

#[test]
fn going_back_to_the_starting_order_brings_a_station_back_from_any_other() {
    let starting = [LIFE_SUPPORT, COOLING, FABRICATION];
    let [a, b, c] = starting;
    // Fabrication is far enough ahead to take everyone when it is first.
    let mut ahead = automated();
    for _ in 0..4 {
        for service in SERVICES {
            upgrade(&mut ahead, Part::Service(service)).unwrap();
        }
        upgrade(&mut ahead, Part::Reactor).unwrap();
        settle(&mut ahead);
    }
    while crew_needed(&ahead, FABRICATION) < ahead.view().crew.headcount {
        upgrade(&mut ahead, Part::Service(FABRICATION)).unwrap();
    }
    settle(&mut ahead);
    let healthy = ahead.view();
    let hour = Duration::from_secs(3_600);

    for other in [[a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]] {
        let mut station = ahead.clone();
        set_order(&mut station, other);
        station.advance(hour);
        assert!(station.view().crew.headcount >= healthy.crew.headcount);
        for part in SERVICES.map(Part::Service) {
            assert_eq!(level(&station, part), level(&ahead, part));
        }

        set_order(&mut station, starting);
        settle(&mut station);

        assert_eq!(crew_at(&station, starting), crew_at(&ahead, starting));
        common::assert_close(station.view().materials.rate, healthy.materials.rate);
    }
}

#[test]
fn it_gives_the_same_result_however_time_is_divided() {
    let mut whole = automated();
    upgrade(&mut whole, Part::Service(FABRICATION)).unwrap();
    upgrade(&mut whole, Part::Service(LIFE_SUPPORT)).unwrap();
    let mut divided = whole.clone();

    whole.advance(Duration::from_millis(60_000));
    for _ in 0..240 {
        divided.advance(Duration::from_millis(250));
    }

    assert_eq!(divided.view(), whole.view());
}

#[test]
fn more_crew_than_are_needed_stay_unassigned() {
    let mut station = automated();
    switch(&mut station, false).unwrap();
    let mut station = with_headcount(&station, 50);

    switch(&mut station, true).unwrap();

    for service in SERVICES {
        assert_eq!(
            operation(&station, service).crew,
            crew_needed(&station, service)
        );
    }
    assert!(station.view().crew.unassigned > 0);
}

#[test]
fn the_offer_the_purchase_the_switch_and_the_order_survive_saving() {
    let offered = with_automation_offered();
    let bought = automated();
    let mut reordered = automated();
    staff_earlier(&mut reordered, FABRICATION).unwrap();
    let mut off = reordered.clone();
    switch(&mut off, false).unwrap();

    for mut left in [offered, bought, reordered, off] {
        let mut resumed = Station::load(&left.save()).unwrap();

        assert_eq!(resumed.view(), left.view());
        for station in [&mut left, &mut resumed] {
            settle(station);
        }
        assert_eq!(resumed.view(), left.view());
    }
}

#[test]
fn a_save_from_before_automation_gets_the_offer_at_once_if_it_has_been_in_full_balance() {
    let been_in_balance = include_str!("saves/before_crew_groups/well_played_for_an_hour.json");
    let not_yet = include_str!("saves/before_crew_groups/well_played_for_five_minutes.json");
    assert!(!been_in_balance.contains("automation"));

    let mut station = Station::load(been_in_balance).unwrap();
    assert!(matches!(
        station.view().automation,
        Some(AutomationView::Offered { .. })
    ));
    let log = station.view().log;
    station.advance(A_MOMENT);
    assert_eq!(station.view().log, log);

    assert_eq!(Station::load(not_yet).unwrap().view().automation, None);
}
