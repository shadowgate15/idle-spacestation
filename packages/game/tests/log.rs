//! What the station writes in its log, and what it leaves out.

mod common;

use std::time::Duration;

use game::{Action, Part, Service, Station};

use common::{
    assign, bring_online, limit_power, new_station, operation, remove, save_up_for, staff, upgrade,
    with_cooling_online, with_fabrication_online, with_headcount, with_life_support_online,
    with_materials,
};

const COOLING: Service = Service::Cooling;
const FABRICATION: Service = Service::Fabrication;
const LIFE_SUPPORT: Service = Service::LifeSupport;

fn log(station: &Station) -> Vec<String> {
    station.view().log
}

fn newest(station: &Station) -> String {
    log(station).swap_remove(0)
}

/// The lines in the log after something happened that weren't there before, newest first.
fn added(station: &mut Station, happen: impl FnOnce(&mut Station)) -> Vec<String> {
    let before = log(station);
    happen(station);
    let mut after = log(station);
    after.retain(|line| !before.contains(line));
    after
}

#[test]
fn a_new_station_has_already_said_it_is_awake() {
    assert!(newest(&new_station()).contains("Power-up complete"));
}

#[test]
fn each_service_offered_and_brought_online_is_logged_once() {
    let mut station = new_station();
    let online = added(&mut station, |station| {
        bring_online(station, FABRICATION).unwrap();
    });
    assert_eq!(online.len(), 1);
    assert!(online[0].contains("Fabrication is online"));

    assign(&mut station, FABRICATION, 2).unwrap();
    save_up_for(&mut station, Part::Service(FABRICATION));
    upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    assert!(newest(&station).contains("found Life support"));
    let online_and_offered = added(&mut station, |station| {
        bring_online(station, LIFE_SUPPORT).unwrap();
    });
    // Cooling is offered as soon as life support is online and power is short.
    assert_eq!(online_and_offered.len(), 2);
    assert!(online_and_offered[0].contains("found Cooling"));
    assert!(online_and_offered[1].contains("Life support is online"));

    let online = added(&mut station, |station| {
        bring_online(station, COOLING).unwrap();
    });
    assert_eq!(online.len(), 1);
    assert!(online[0].contains("Cooling is online"));
}

#[test]
fn an_upgrade_is_logged() {
    let mut station = with_materials(&with_cooling_online(), 1e6);
    bring_online(&mut station, LIFE_SUPPORT).unwrap();

    for (part, name) in [
        (Part::Reactor, "reactor"),
        (Part::Service(FABRICATION), "Fabrication"),
        (Part::Service(COOLING), "Cooling"),
        (Part::Service(LIFE_SUPPORT), "Life support"),
    ] {
        upgrade(&mut station, part).unwrap();
        let line = newest(&station);
        assert!(line.contains(name) && line.contains("upgraded"), "{line}");
    }
}

#[test]
fn repeated_upgrades_share_one_line_and_vary_it() {
    let mut station = with_materials(&with_fabrication_online(), 1e9);
    upgrade(&mut station, Part::Reactor).unwrap();
    let (first, lines) = (newest(&station), log(&station).len());

    upgrade(&mut station, Part::Reactor).unwrap();

    assert_ne!(newest(&station), first);
    for _ in 0..10 {
        upgrade(&mut station, Part::Reactor).unwrap();
        assert_eq!(log(&station).len(), lines);
        assert!(newest(&station).contains("reactor has been upgraded"));
    }
}

#[test]
fn refused_and_routine_actions_are_not_logged() {
    let mut station = with_fabrication_online();
    let lines = added(&mut station, |station| {
        assign(station, FABRICATION, 1).unwrap();
        upgrade(station, Part::Reactor).unwrap_err();
        bring_online(station, FABRICATION).unwrap_err();
        station
            .apply(Action::Rename {
                name: "Minor Rattle",
            })
            .unwrap();
    });
    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn time_passing_uneventfully_adds_nothing() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 2).unwrap();
    save_up_for(&mut station, Part::Reactor);

    let lines = added(&mut station, |station| {
        station.advance(Duration::from_secs(3_600));
    });

    assert_eq!(lines, Vec::<String>::new());
}

/// This many crew are aboard, with power to spare and room for more of them.
fn with_room_for_arrivals(headcount: u64) -> Station {
    with_life_support_upgraded(25, headcount)
}

/// The same, with the room that this many life support upgrades make.
fn with_life_support_upgraded(upgrades: u64, headcount: u64) -> Station {
    let mut station = with_materials(&with_life_support_online(), 1e12);
    for _ in 0..upgrades {
        upgrade(&mut station, Part::Service(LIFE_SUPPORT)).unwrap();
    }
    while station.view().power.shortfall > 0.0 {
        upgrade(&mut station, Part::Reactor).unwrap();
        station.advance(Duration::from_secs(3));
    }
    let mut station = with_headcount(&station, headcount);
    staff(&mut station, &[(LIFE_SUPPORT, u64::MAX)]);
    station.advance(Duration::from_secs(3));
    assert_eq!(station.view().power.shortfall, 0.0);
    station
}

/// Another life support upgrade makes room for more crew, run by some of those
/// aboard, with the power for it.
fn make_more_room(station: &mut Station) {
    upgrade(station, Part::Service(LIFE_SUPPORT)).unwrap();
    while station.view().power.shortfall > 0.0 {
        upgrade(station, Part::Reactor).unwrap();
        station.advance(Duration::from_secs(3));
    }
    assign(station, LIFE_SUPPORT, u64::MAX).unwrap();
}

/// Advances until the next crew have arrived.
fn await_arrival(station: &mut Station) {
    let headcount = station.view().crew.headcount;
    while station.view().crew.headcount == headcount {
        let due = station.view().crew.next_arrival.expect("there is room");
        station.advance(due.max(Duration::from_millis(100)));
    }
}

fn aboard(station: &Station) -> String {
    format!("{} aboard", station.view().crew.headcount)
}

#[test]
fn arrivals_share_one_line_that_keeps_up_with_the_headcount_and_varies() {
    let mut station = with_room_for_arrivals(60);
    let mut last = String::new();
    for _ in 0..6 {
        make_more_room(&mut station);
        let mut lines = added(&mut station, await_arrival);
        lines.retain(|line| line.contains("aboard."));

        // However many arrive together, they get one line.
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].starts_with(&aboard(&station)), "{lines:?}");
        let remark = lines[0].split_once(". ").unwrap().1.to_string();
        assert_ne!(remark, last);
        last = remark;
        assert_eq!(count(&station, "aboard."), 1);
    }
}

const A_WHILE: Duration = Duration::from_secs(60);
const A_MOMENT: Duration = Duration::from_secs(1);

/// How many lines of the log say this.
fn count(station: &Station, words: &str) -> usize {
    log(station)
        .iter()
        .filter(|line| line.contains(words))
        .count()
}

/// Fabrication is fully staffed and needs more power than there is, but not for long enough yet
/// for the station to have remarked on it. Limiting it to 50% ends the shortage.
fn just_short_of_power() -> Station {
    let mut station = with_materials(&with_fabrication_online(), 1e6);
    assign(&mut station, FABRICATION, 2).unwrap();
    while station.view().power.shortfall == 0.0 {
        upgrade(&mut station, Part::Service(FABRICATION)).unwrap();
    }
    station
}

#[test]
fn a_shortage_of_power_is_logged_when_it_starts_and_when_it_clears() {
    let mut station = just_short_of_power();
    station.advance(A_WHILE);
    assert_eq!(count(&station, "short of power"), 1);
    assert_eq!(count(&station, "enough power again"), 0);

    limit_power(&mut station, FABRICATION, 50).unwrap();
    assert_eq!(station.view().power.shortfall, 0.0);
    station.advance(A_WHILE);

    assert!(newest(&station).contains("enough power again"));
}

#[test]
fn a_shortage_of_crew_is_logged_when_it_starts_and_when_it_clears() {
    let mut station = just_short_of_power();
    station.advance(A_WHILE);
    assert_eq!(count(&station, "need more crew"), 1);

    let mut station = with_headcount(&station, 10);
    station.advance(A_WHILE);

    assert_eq!(count(&station, "enough crew"), 1);
}

#[test]
fn a_shortage_of_room_is_logged_when_it_starts_and_when_it_clears() {
    let mut station = with_room_for_arrivals(30);
    staff(&mut station, &[]);
    station.advance(A_WHILE);
    assert!(newest(&station).contains("more crew than room"));

    staff(&mut station, &[(LIFE_SUPPORT, u64::MAX)]);
    station.advance(A_WHILE);

    assert_eq!(count(&station, "room for everyone again"), 1);
}

#[test]
fn a_shortage_that_passes_in_a_moment_is_not_logged() {
    let mut station = just_short_of_power();
    limit_power(&mut station, FABRICATION, 50).unwrap();
    // The crew are still short, so let the station say so first.
    station.advance(A_WHILE);

    let lines = added(&mut station, |station| {
        for _ in 0..100 {
            limit_power(station, FABRICATION, 100).unwrap();
            station.advance(A_MOMENT);
            limit_power(station, FABRICATION, 50).unwrap();
            station.advance(A_MOMENT);
        }
    });

    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn a_shortage_that_almost_clears_is_not_logged_again() {
    let mut station = just_short_of_power();
    station.advance(A_WHILE);
    // The highest limit at which there is still a shortage, if only just.
    let barely_short = (0..=100)
        .step_by(10)
        .find(|&percent| {
            limit_power(&mut station, FABRICATION, percent).unwrap();
            station.view().power.shortfall > 0.0
        })
        .unwrap();
    let before = log(&station);

    for percent in [barely_short, 100].repeat(20) {
        limit_power(&mut station, FABRICATION, percent).unwrap();
        station.advance(A_WHILE);
    }

    assert_eq!(log(&station), before);
}

#[test]
fn a_shortage_that_keeps_returning_does_not_fill_the_log() {
    let mut station = just_short_of_power();
    for percent in [50, 100].repeat(20) {
        limit_power(&mut station, FABRICATION, percent).unwrap();
        station.advance(A_WHILE);
    }

    assert!(newest(&station).contains("short of power"));
    assert_eq!(count(&station, "short of power"), 1);
    assert_eq!(count(&station, "enough power again"), 1);
}

#[test]
fn the_log_does_not_depend_on_how_time_is_divided_or_on_saving_between() {
    // Something is about to start, clear or arrive in each.
    for start in [just_short_of_power(), with_room_for_arrivals(30)] {
        let mut in_one_go = start.clone();
        in_one_go.advance(Duration::from_secs(90));

        let mut in_pieces = start;
        for _ in 0..360 {
            in_pieces.advance(Duration::from_millis(250));
            in_pieces = Station::load(&in_pieces.save()).unwrap();
        }

        assert_eq!(log(&in_pieces), log(&in_one_go));
    }
}

/// All three services are online and running fully.
fn in_full_balance() -> Station {
    let mut station = with_room_for_arrivals(40);
    staff(
        &mut station,
        &[
            (LIFE_SUPPORT, u64::MAX),
            (COOLING, u64::MAX),
            (FABRICATION, u64::MAX),
        ],
    );
    station.advance(A_MOMENT);
    for service in [LIFE_SUPPORT, COOLING, FABRICATION] {
        assert_eq!(operation(&station, service).efficiency, 1.0);
    }
    station
}

#[test]
fn the_first_full_balance_is_marked_only_once() {
    let mut station = in_full_balance();
    assert_eq!(count(&station, "First full balance"), 1);

    remove(&mut station, FABRICATION, 1).unwrap();
    station.advance(A_MOMENT);
    upgrade(&mut station, Part::Reactor).unwrap();
    assign(&mut station, FABRICATION, 1).unwrap();
    station.advance(A_MOMENT);

    assert_eq!(operation(&station, FABRICATION).efficiency, 1.0);
    assert_eq!(count(&station, "First full balance"), 1);
    // It stays where it was, below what has happened since.
    let place = |words| log(&station).iter().position(|line| line.contains(words));
    assert!(place("First full balance") > place("reactor has been upgraded"));
}

#[test]
fn balance_without_all_three_services_is_not_the_milestone() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 2).unwrap();
    station.advance(A_WHILE);

    assert_eq!(operation(&station, FABRICATION).efficiency, 1.0);
    assert_eq!(count(&station, "First full balance"), 0);
}

#[test]
fn passing_fifty_crew_is_marked_only_once_even_by_a_group_that_skips_it() {
    let mut station = with_room_for_arrivals(48);
    assert_eq!(count(&station, "complaints list"), 0);

    await_arrival(&mut station);
    assert!(station.view().crew.headcount > 50);
    assert!(newest(&station).contains("complaints list"));

    make_more_room(&mut station);
    await_arrival(&mut station);
    assert!(newest(&station).starts_with(&aboard(&station)));
    assert_eq!(count(&station, "complaints list"), 1);
}

#[test]
fn a_milestone_is_not_marked_again_after_resuming() {
    let mut left = in_full_balance();
    remove(&mut left, FABRICATION, 1).unwrap();
    upgrade(&mut left, Part::Reactor).unwrap();

    let mut resumed = Station::load(&left.save()).unwrap();
    assign(&mut resumed, FABRICATION, 1).unwrap();
    resumed.advance(A_MOMENT);

    assert_eq!(count(&resumed, "First full balance"), 1);
    assert!(!newest(&resumed).contains("First full balance"));
}

const FIRST_HINT: &str = "the size of another station";
const SECOND_HINT: &str = "launch another station";

/// How many times each hint about launching is in the log.
fn hints(station: &Station) -> [usize; 2] {
    [FIRST_HINT, SECOND_HINT].map(|hint| count(station, hint))
}

#[test]
fn each_hint_about_launching_is_logged_once_as_the_crew_grows() {
    let mut station = with_room_for_arrivals(20);
    assert_eq!(hints(&station), [0, 0]);

    await_arrival(&mut station);
    assert_eq!(hints(&station), [1, 0]);

    // The second needs a larger crew than the first, but comes well before construction does.
    while hints(&station) == [1, 0] {
        make_more_room(&mut station);
        await_arrival(&mut station);
        assert_eq!(station.view().construction, None);
    }
    assert_eq!(hints(&station), [1, 1]);

    // Neither is said again, so later lines stay above them.
    let mut station = Station::load(&station.save()).unwrap();
    make_more_room(&mut station);
    await_arrival(&mut station);
    assert_eq!(hints(&station), [1, 1]);
    assert!(newest(&station).starts_with(&aboard(&station)));
}

#[test]
fn a_group_large_enough_for_the_last_hint_and_construction_brings_the_hint_first() {
    let mut station = with_life_support_upgraded(50, 60);
    assert_eq!(hints(&station)[1], 0);
    assert_eq!(station.view().construction, None);

    let lines = added(&mut station, await_arrival);

    let place = |words| lines.iter().position(|line| line.contains(words));
    let (offer, hint) = (place("found Construction"), place(SECOND_HINT));
    assert!(offer.is_some() && hint.is_some(), "{lines:?}");
    // The newest line comes first.
    assert!(offer < hint, "{lines:?}");
}

#[test]
fn a_saved_station_past_both_hints_gets_only_the_later_one() {
    let mut station = with_headcount(&with_fabrication_online(), 150);
    assert_eq!(hints(&station), [0, 1]);

    station.advance(A_WHILE);
    assert_eq!(hints(&station), [0, 1]);

    let mut resumed = Station::load(&station.save()).unwrap();
    resumed.advance(A_WHILE);
    assert_eq!(hints(&resumed), [0, 1]);
}
