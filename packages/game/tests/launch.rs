//! Launching the new station, and what is kept of it afterwards.

mod common;

use std::time::Duration;

use game::{
    another_name, suggested_name, Action, AutomationView, ConstructionView, Event, Launch,
    LoadError, Part, Refusal, Service, Station,
};

use serde_json::{json, Value};

use common::{
    assert_close, assign, at_its_best_after, bring_online, building, construction, is_thriving,
    limit_power, new_station, operation, ready_to_build, remove, staff, start_stage, upgrade,
    with_every_stage_finished, with_everything_online, with_headcount, with_materials,
    with_stage_finished, LARGE_BEFORE_CONSTRUCTION,
};

const CONSTRUCTION: Service = Service::Construction;
const FABRICATION: Service = Service::Fabrication;
const COOLING: Service = Service::Cooling;
const LIFE_SUPPORT: Service = Service::LifeSupport;

const NAME: &str = "Second Opinion";
const MINUTE: Duration = Duration::from_secs(60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn launch(station: &mut Station) -> Result<(), Refusal> {
    station.apply(Action::Launch { name: NAME })
}

fn record(station: &Station) -> Option<Launch> {
    match construction(station) {
        Some(ConstructionView::Launched(launch)) => Some(launch),
        _ => None,
    }
}

fn is_ready(station: &Station) -> bool {
    construction(station) == Some(ConstructionView::ReadyToLaunch)
}

fn with_new_station_launched() -> Station {
    let mut station = with_every_stage_finished();
    launch(&mut station).unwrap();
    station
}

/// How many crew work at each of the first three services.
fn crew_at_work(station: &Station) -> [u64; 3] {
    [LIFE_SUPPORT, COOLING, FABRICATION].map(|service| operation(station, service).crew)
}

#[test]
fn the_new_station_waits_until_the_player_launches_it() {
    let mut station = with_every_stage_finished();
    assert!(is_ready(&station));
    station.advance(30 * DAY);
    assert!(is_ready(&station));
    assert_eq!(record(&station), None);

    station
        .apply(Action::Launch {
            name: "  Second Opinion ",
        })
        .unwrap();

    assert!(!is_ready(&station));
    assert_eq!(record(&station).unwrap().name, NAME);
    assert!(station.take_events().contains(&Event::Launched));
    let line = station.view().log[0].clone();
    assert!(
        line.contains(NAME) && line.contains("wo of my crew"),
        "{line}"
    );
}

#[test]
fn launching_is_refused_until_every_stage_is_finished() {
    let offered = Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap();
    for (mut station, refusal) in [
        (new_station(), Refusal::NotOffered),
        (offered, Refusal::NotOnline),
        (ready_to_build(), Refusal::NotBuilt),
        (building(), Refusal::NotBuilt),
        (with_stage_finished(), Refusal::NotBuilt),
    ] {
        let before = station.view();
        assert_eq!(launch(&mut station), Err(refusal));
        assert_eq!(station.view(), before);
    }
}

#[test]
fn a_station_launches_only_once() {
    let mut station = with_new_station_launched();
    let before = station.view();

    let again = station.apply(Action::Launch { name: "Another" });

    assert_eq!(again, Err(Refusal::AlreadyLaunched));
    assert_eq!(station.view(), before);
}

#[test]
fn the_new_stations_name_follows_the_same_rules_as_the_stations_own() {
    let mut station = with_every_stage_finished();
    let before = station.view();

    for (name, refusal) in [
        ("  ".to_string(), Refusal::NameBlank),
        ("é".repeat(1000), Refusal::NameTooLong),
    ] {
        assert_eq!(station.apply(Action::Launch { name: &name }), Err(refusal));
    }

    assert_eq!(station.view(), before);
}

#[test]
fn a_name_suggested_for_the_new_station_is_never_the_stations_own() {
    for choice in (0..100).chain([u64::MAX]) {
        let own = suggested_name(choice);
        let suggested = another_name(choice, own);
        assert_ne!(suggested, own);

        let mut station = new_station();
        station.apply(Action::Rename { name: suggested }).unwrap();
        assert_eq!(station.view().name, suggested);
        assert_eq!(another_name(choice, "Anything else"), own);
    }
}

#[test]
fn two_unassigned_crew_leave_first() {
    let mut station = with_every_stage_finished();
    let before = station.view().crew;
    let at_work = crew_at_work(&station);
    assert!(before.unassigned >= 2);

    launch(&mut station).unwrap();

    let after = station.view().crew;
    assert_eq!(after.headcount, before.headcount - 2);
    assert_eq!(after.unassigned, before.unassigned - 2);
    assert_eq!(crew_at_work(&station), at_work);
}

#[test]
fn those_at_the_service_staffed_last_leave_when_too_few_are_unassigned() {
    let ready = with_every_stage_finished();
    // By hand, with one unassigned, the other comes from the end of the order.
    let mut station = with_headcount(&ready, crew_at_work(&ready).iter().sum::<u64>() + 1);
    let [life_support, cooling, fabrication] = crew_at_work(&station);
    let mut nobody_making = station.clone();
    launch(&mut station).unwrap();
    assert_eq!(
        crew_at_work(&station),
        [life_support, cooling, fabrication - 1]
    );
    assert_eq!(station.view().crew.unassigned, 0);

    // With nobody there, they come from the one before it.
    staff(
        &mut nobody_making,
        &[(LIFE_SUPPORT, u64::MAX), (COOLING, u64::MAX)],
    );
    let mut nobody_making = with_headcount(&nobody_making, life_support + cooling);
    launch(&mut nobody_making).unwrap();
    assert_eq!(crew_at_work(&nobody_making), [life_support, cooling - 2, 0]);

    // The player can change which is last.
    let mut automated = with_headcount(&ready, crew_at_work(&ready).iter().sum());
    for action in [
        Action::StaffLater { service: COOLING },
        Action::SwitchAutomation { is_on: true },
    ] {
        automated.apply(action).unwrap();
    }
    launch(&mut automated).unwrap();
    assert_eq!(
        crew_at_work(&automated),
        [life_support, cooling - 2, fabrication]
    );
}

#[test]
fn construction_shuts_down_for_good_and_leaves_the_rest_as_it_was() {
    let mut station = with_every_stage_finished();
    let before = station.view();

    launch(&mut station).unwrap();

    let after = station.view();
    let kept = record(&station);
    assert!(kept.is_some());
    let service = after.service(CONSTRUCTION).unwrap();
    assert_eq!((service.power_needed, service.crew_needed), (0.0, 0));
    assert_eq!(after.balance, before.balance);
    assert_eq!(after.power, before.power);
    assert_eq!(after.materials, before.materials);
    let Some(AutomationView::Bought { order, .. }) = &after.automation else {
        panic!("automation was bought");
    };
    assert!(!order.contains(&CONSTRUCTION));
    assert_eq!(order.len(), 3);

    for (refused, refusal) in [
        (
            bring_online(&mut station, CONSTRUCTION),
            Refusal::AlreadyLaunched,
        ),
        (start_stage(&mut station), Refusal::AlreadyLaunched),
        (assign(&mut station, CONSTRUCTION, 1), Refusal::NotOnline),
        (remove(&mut station, CONSTRUCTION, 1), Refusal::NotOnline),
        (
            limit_power(&mut station, CONSTRUCTION, 50),
            Refusal::NotOnline,
        ),
        (
            upgrade(&mut station, Part::Service(CONSTRUCTION)),
            Refusal::NotOnline,
        ),
    ] {
        assert_eq!(refused, Err(refusal));
    }
    assert_eq!(station.view(), after);

    station.advance(DAY);
    assert_eq!(record(&station), kept);
    assert!(station.view().materials.stock > after.materials.stock);
}

#[test]
fn the_headline_says_the_new_station_is_ready_when_nothing_is_short() {
    let mut station = at_its_best_after(&with_every_stage_finished(), &[]);
    assert!(is_thriving(&station));
    let ready = station.view().headline;
    assert!(ready.contains("new station is ready"), "{ready}");

    let mut short = station.clone();
    remove(&mut short, COOLING, u64::MAX).unwrap();
    assert!(short.view().headline.contains("Cooling"));

    launch(&mut station).unwrap();
    assert_ne!(station.view().headline, ready);
}

/// The same station with a new one ready to launch, by way of an edited save. Building it takes far
/// more play than the facts about a run need.
fn with_new_station_ready(station: &Station) -> Station {
    let mut save: serde_json::Value = serde_json::from_str(&station.save()).unwrap();
    save["station"]["services"]["Construction"] =
        json!({ "Online": { "level": 1, "crew": 0, "power_limit": 100 } });
    save["station"]["construction"]["stages_finished"] = 4.into();
    Station::load(&save.to_string()).unwrap()
}

fn launched_from(station: &Station) -> Launch {
    let mut station = with_new_station_ready(station);
    launch(&mut station).unwrap();
    record(&station).unwrap()
}

#[test]
fn the_record_tells_how_the_run_went() {
    let mut station = new_station();
    bring_online(&mut station, FABRICATION).unwrap();
    assign(&mut station, FABRICATION, 2).unwrap();
    let start = station.view().materials;
    station.advance(MINUTE);
    station.advance_through_absence(DAY).unwrap();
    station.advance(Duration::from_millis(12_345));
    let made = station.view().materials.stock - start.stock;
    // Spending doesn't change what was made.
    for part in [Part::Reactor, Part::Reactor, Part::Service(FABRICATION)] {
        upgrade(&mut station, part).unwrap();
    }

    let launch = launched_from(&station);

    assert_eq!(launch.name, NAME);
    assert_eq!(
        launch.lasted,
        Some(MINUTE + DAY + Duration::from_millis(12_345))
    );
    assert_close(launch.materials_made.unwrap(), made);
    assert_eq!(launch.upgrades, 3);
    assert_eq!(launch.crew, 0, "the only two went with it");
}

#[test]
fn the_record_does_not_depend_on_how_time_was_divided() {
    let station = with_everything_online();
    let (mut whole, mut divided) = (station.clone(), station);

    whole.advance(DAY / 4);
    for _ in 0..6 * 60 {
        divided.advance(MINUTE);
    }

    let (whole, divided) = (launched_from(&whole), launched_from(&divided));
    assert_eq!(whole.lasted, divided.lasted);
    assert_close(
        whole.materials_made.unwrap(),
        divided.materials_made.unwrap(),
    );
    assert_eq!(whole.crew, divided.crew);
}

#[test]
fn the_record_keeps_the_moment_of_the_launch() {
    let mut station = with_new_station_ready(&with_everything_online());
    launch(&mut station).unwrap();
    let kept = record(&station).unwrap();
    assert_eq!(kept.crew, station.view().crew.headcount);

    let mut station = with_materials(&station, 1e6);
    upgrade(&mut station, Part::Reactor).unwrap();
    station.advance(DAY);

    assert_eq!(record(&station).unwrap(), kept);
}

#[test]
fn what_an_older_save_never_recorded_stays_unknown() {
    // It is from before a run's length and Materials were recorded.
    let mut station = with_every_stage_finished();
    station.advance(DAY);
    let mut station = Station::load(&station.save()).unwrap();
    let view = station.view();

    launch(&mut station).unwrap();

    let launch = record(&station).unwrap();
    assert_eq!((launch.lasted, launch.materials_made), (None, None));
    assert_eq!(launch.crew, view.crew.headcount - 2);
    let levels = [LIFE_SUPPORT, COOLING, FABRICATION]
        .map(|service| operation(&station, service).level)
        .iter()
        .sum::<u64>()
        + view.reactor.level;
    assert_eq!(launch.upgrades, levels - 4);
}

#[test]
fn the_log_counts_the_crew_who_were_aboard_at_the_last_arrival() {
    let mut station = with_everything_online();
    station.advance(MINUTE);
    let arrival = |station: &Station| {
        let log = station.view().log;
        log.into_iter().find(|line| line.contains(" aboard. "))
    };
    let mut station = with_new_station_ready(&station);
    let before = arrival(&station);
    assert!(before.is_some());

    launch(&mut station).unwrap();
    assert_eq!(arrival(&station), before);

    // There is room for two more now, and their arrival is news.
    station.take_events();
    station.advance(MINUTE);
    assert!(station.take_events().contains(&Event::Arrived));
    let headcount = station.view().crew.headcount;
    assert!(arrival(&station)
        .unwrap()
        .starts_with(&format!("{headcount} aboard")));
}

#[test]
fn a_launch_is_kept_in_the_save_and_not_repeated() {
    // The smallest crew there can be all leave with it.
    let smallest = with_new_station_ready(&new_station());
    for mut left in [with_every_stage_finished(), smallest] {
        launch(&mut left).unwrap();

        let mut resumed = Station::load(&left.save()).unwrap();

        assert_eq!(resumed.view(), left.view());
        assert_eq!(resumed.take_events(), []);
        assert_eq!(launch(&mut resumed), Err(Refusal::AlreadyLaunched));
        for station in [&mut left, &mut resumed] {
            station.advance(DAY);
        }
        assert_eq!(resumed.view(), left.view());
        assert!(Station::load(&left.save()).is_ok());
    }
}

#[test]
fn a_save_describing_an_impossible_launch_is_reported_as_unreadable() {
    let mut launched = with_new_station_ready(&with_everything_online());
    let ready = launched.save();
    launch(&mut launched).unwrap();
    let load = |text: &str, field: &str, value: Value| {
        let mut save: Value = serde_json::from_str(text).unwrap();
        *save.pointer_mut(field).unwrap() = value;
        Station::load(&save.to_string())
    };
    let launched = launched.save();
    let record: Value = serde_json::from_str::<Value>(&launched).unwrap()["station"]
        ["construction"]["launch"]
        .clone();
    const LAUNCH: &str = "/station/construction/launch";

    assert!(load(&launched, LAUNCH, record.clone()).is_ok());
    let online = json!({ "Online": { "level": 1, "crew": 0, "power_limit": 100 } });
    for (text, field, value) in [
        // Construction shuts down at the launch, and only then.
        (&ready, LAUNCH, record),
        (&launched, LAUNCH, Value::Null),
        (&ready, "/station/services/Construction", json!("ShutDown")),
        (&launched, "/station/services/Construction", online),
        (
            &launched,
            "/station/services/Construction",
            json!("Offered"),
        ),
        // Nothing else ever does.
        (&launched, "/station/services/Cooling", json!("ShutDown")),
        (&launched, "/station/construction/stages_finished", json!(3)),
        (
            &launched,
            "/station/construction/worked",
            json!({ "secs": 0, "nanos": 0 }),
        ),
        // The player couldn't have given it this name.
        (&launched, "/station/construction/launch/name", json!(" ")),
        (
            &launched,
            "/station/construction/launch/materials_made",
            json!(-1.0),
        ),
        (&launched, "/station/run/materials_made", json!(-1.0)),
        // The station remarks on every launch.
        (&launched, "/station/log", json!(["Woke"])),
        (&ready, "/station/log", json!(["Launched"])),
    ] {
        assert_eq!(
            load(text, field, value.clone()).map(|_| ()),
            Err(LoadError::Unreadable),
            "{field} = {value}"
        );
    }
}
