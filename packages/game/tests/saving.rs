//! Leaving a station and finding it again.

mod common;

use std::{fs, path::PathBuf, time::Duration};

use game::{
    AutomationView, ConstructionView, LoadError, Part, Refusal, Service, ServiceCondition, Stage,
    Station,
};
use serde_json::{json, Value};

use common::{
    assign, operation, remove, save_up_for, settle, upgrade, with_cooling_online,
    with_fabrication_online, with_materials,
};

const FABRICATION: Service = Service::Fabrication;

/// A station left at a moment that falls between time steps.
fn a_station_in_play() -> Station {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 1).unwrap();
    for part in [Part::Reactor, Part::Service(FABRICATION)] {
        save_up_for(&mut station, part);
        upgrade(&mut station, part).unwrap();
    }
    station.advance(Duration::from_millis(98_765));
    station
}

#[test]
fn a_loaded_station_is_as_it_was_left_and_carries_on_the_same() {
    let mut left = a_station_in_play();

    let mut resumed = Station::load(&left.save()).unwrap();

    assert_eq!(resumed.view(), left.view());
    for station in [&mut left, &mut resumed] {
        station.advance(Duration::from_millis(12_345));
    }
    assert_eq!(resumed.view(), left.view());
}

#[test]
fn a_station_whose_output_is_still_changing_can_be_resumed() {
    let mut rising = with_cooling_online();
    remove(&mut rising, FABRICATION, 1).unwrap();
    assign(&mut rising, Service::Cooling, 1).unwrap();
    rising.advance(Duration::from_millis(200));
    // The minimum output of a reactor just upgraded is above what it gives yet.
    let mut just_upgraded = with_materials(&with_fabrication_online(), 1e6);
    for _ in 0..3 {
        upgrade(&mut just_upgraded, Part::Reactor).unwrap();
    }

    for mut left in [rising, just_upgraded] {
        let mut resumed = Station::load(&left.save()).unwrap();

        assert_eq!(resumed.view(), left.view());
        for station in [&mut left, &mut resumed] {
            settle(station);
        }
        assert_eq!(resumed.view(), left.view());
    }
}

#[test]
fn text_that_is_not_a_whole_save_is_reported_as_unreadable() {
    let save = a_station_in_play().save();
    let cut_short = &save[..save.len() / 2];

    for text in ["", "hello", "{}", "null", cut_short] {
        assert_eq!(
            Station::load(text).unwrap_err(),
            LoadError::Unreadable,
            "{text}"
        );
    }
}

#[test]
fn a_save_from_before_any_that_can_be_read_is_reported_as_incompatible() {
    let text = r#"{"version":4,"station":{"shape":"long forgotten"}}"#;

    assert_eq!(Station::load(text).unwrap_err(), LoadError::Incompatible);
}

#[test]
fn a_save_from_a_newer_version_is_recognized_whatever_it_holds() {
    for text in [
        r#"{"version":9999,"station":{"shape":"not known yet"}}"#,
        r#"{"version":9999,"saved_at":"some other way to tell the time","stations":[]}"#,
    ] {
        assert_eq!(Station::load(text).unwrap_err(), LoadError::Newer, "{text}");
    }
}

/// A save with something of everything that a young station has, to change for other tests.
const SAVE_IN_PLAY: &str = include_str!("saves/version_5/in_play.json");

const SAMPLE_LOST: &str =
    "A station that a player may have is no longer resumed as it was. See \"Changing what is \
     saved\" in packages/game/README.md";

/// Samples of what each version wrote. They are never edited, and a new version adds its own.
#[test]
fn every_sample_save_can_be_resumed_and_saved_again() {
    let samples = sample_saves();
    assert!(!samples.is_empty());

    for path in samples {
        let text = fs::read_to_string(&path).unwrap();
        let name = path.display();
        let station =
            Station::load(&text).unwrap_or_else(|error| panic!("{name}: {error} {SAMPLE_LOST}"));

        let again = Station::load(&station.save()).unwrap();

        assert_eq!(again.view(), station.view(), "{name}");
    }
}

fn sample_saves() -> Vec<PathBuf> {
    let mut folders = vec![PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/saves"
    ))];
    let mut saves = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "json")
            {
                saves.push(path);
            }
        }
    }
    saves
}

#[test]
fn a_young_station_from_version_5_is_as_it_was_left() {
    let station = Station::load(SAVE_IN_PLAY).expect(SAMPLE_LOST);

    let view = station.view();
    assert_eq!(view.name, "Long Patience");
    assert_eq!(view.reactor.output, 9.5);
    assert_eq!(view.reactor.level, 2);
    assert_eq!(view.crew.headcount, 3);
    assert_eq!(view.crew.unassigned, 2);
    assert_eq!(view.materials.stock, 41.25);
    assert_eq!(operation(&station, FABRICATION).crew, 1);
    assert_eq!(operation(&station, FABRICATION).level, 3);
    assert_eq!(operation(&station, FABRICATION).power_limit.percent(), 60);
    assert_eq!(
        view.service(Service::Cooling).unwrap().condition,
        ServiceCondition::Offered
    );
    assert_eq!(view.log.len(), 3);
    assert!(view.log[0].contains("Cooling"));
}

#[test]
fn an_automated_station_from_version_5_is_as_it_was_left() {
    let text = include_str!("saves/version_5/automated.json");

    let station = Station::load(text).expect(SAMPLE_LOST);

    let view = station.view();
    assert_eq!(view.reactor.level, 4);
    assert_eq!(view.crew.headcount, 24);
    assert_eq!(operation(&station, FABRICATION).level, 7);
    assert_eq!(
        view.automation,
        Some(AutomationView::Bought {
            is_on: true,
            order: vec![Service::LifeSupport, Service::Cooling, FABRICATION],
        })
    );
}

#[test]
fn a_station_building_another_from_version_5_is_as_it_was_left() {
    let text = include_str!("saves/version_5/building.json");

    let station = Station::load(text).expect(SAMPLE_LOST);

    let view = station.view();
    assert_eq!(view.name, "Patient Lantern");
    assert_eq!(view.reactor.level, 50);
    assert_eq!(view.crew.headcount, 288);
    assert_eq!(view.materials.stock, 127_664.837_677_462_07);
    for (service, level, crew) in [
        (Service::Fabrication, 58, 116),
        (Service::LifeSupport, 71, 72),
        (Service::Cooling, 62, 63),
    ] {
        assert_eq!(operation(&station, service).level, level);
        assert_eq!(operation(&station, service).crew, crew);
    }
    assert!(matches!(
        view.automation,
        Some(AutomationView::Bought { is_on: true, .. })
    ));
    let Some(ConstructionView::Building { stage, .. }) = view.construction else {
        panic!("{:?}", view.construction);
    };
    assert_eq!(stage.stage, Stage::LifeSupport);
    assert_eq!(view.log.len(), 32);
    assert_eq!(
        game::saved_at(text),
        Some(Duration::from_millis(1_798_934_412_723))
    );
}

#[test]
fn a_station_that_has_launched_another_from_version_5_is_as_it_was_left() {
    let station = Station::load(include_str!("saves/version_5/launched.json")).expect(SAMPLE_LOST);

    let view = station.view();
    assert_eq!(view.reactor.level, 63);
    assert_eq!(view.crew.headcount, 360);
    let Some(ConstructionView::Launched(launch)) = view.construction else {
        panic!("{:?}", view.construction);
    };
    assert_eq!(launch.name, "Long Patience");
    assert_eq!(launch.lasted, Some(Duration::from_millis(195_332_750)));
    assert_eq!(launch.materials_made, Some(97_293_812.592_250_02));
    assert_eq!(launch.upgrades, 287);
    assert_eq!(launch.crew, 358);
}

#[test]
fn a_save_describing_an_impossible_station_is_reported_as_unreadable() {
    let impossible = [
        ("/station/materials", json!(-1.0)),
        ("/station/materials", json!(null)),
        ("/station/reactor/output", json!(-1.0)),
        ("/station/reactor/output", json!(1e300)),
        ("/station/reactor/level", json!(0)),
        ("/station/reactor/level", json!(u64::MAX)),
        ("/station/services/Fabrication/Online/level", json!(0)),
        (
            "/station/services/Fabrication/Online/level",
            json!(u64::MAX),
        ),
        // Nobody leaves before a launch, so the first crew are still aboard.
        ("/station/headcount", json!(0)),
        ("/station/headcount", json!(-1)),
        ("/station/headcount", json!(u64::MAX)),
        ("/station/services/Fabrication/Online/crew", json!(u64::MAX)),
        // Limits are set in even steps, up to the whole need.
        (
            "/station/services/Fabrication/Online/power_limit",
            json!(55),
        ),
        (
            "/station/services/Fabrication/Online/power_limit",
            json!(110),
        ),
        // Longer than anyone takes to arrive.
        ("/station/next_arrival_in/secs", json!(1_000_000)),
        ("/station/next_arrival_in/secs", json!(u64::MAX)),
        // Fabrication is always offered first.
        ("/station/services", json!({})),
        ("/station/services", json!({ "Cooling": "Offered" })),
        ("/station/services", json!({ "Teleporter": "Offered" })),
        // The player couldn't have given it these names.
        ("/station/name", json!("")),
        ("/station/name", json!(" Long Patience")),
        ("/station/name", json!("é".repeat(1000))),
        // It would take years to catch up on, or more time than there is.
        ("/station/pending_time/secs", json!(4_000_000_000_u64)),
        ("/station/pending_time/secs", json!(u64::MAX)),
        // The station would already have remarked on it.
        ("/station/shortages/Crew/changed_for/secs", json!(u64::MAX)),
        // Something that happens again moves its line rather than adding another.
        ("/station/log", json!(["Woke", "Woke"])),
        ("/station/log", json!(["Exploded"])),
        // It is offered at the first full balance, which the log would hold.
        ("/station/automation", json!("Offered")),
        (
            "/station/automation",
            automation_bought(&["LifeSupport", "Cooling", "Fabrication"]),
        ),
    ];

    for (field, value) in impossible {
        let text = save_in_play_with(&[(field, value.clone())]);
        assert!(
            matches!(Station::load(&text), Err(LoadError::Unreadable)),
            "{field} = {value} was accepted"
        );
    }
}

fn automation_bought(order: &[&str]) -> Value {
    json!({ "Bought": { "is_on": true, "order": order } })
}

#[test]
fn a_save_whose_automation_misses_or_repeats_a_service_is_reported_as_unreadable() {
    let load = |order: &[&str]| {
        Station::load(&save_in_play_with(&[
            ("/station/log", json!(["FirstFullBalance"])),
            ("/station/automation", automation_bought(order)),
        ]))
    };

    assert!(load(&["Cooling", "Fabrication", "LifeSupport"]).is_ok());
    for order in [
        &["Cooling", "Cooling", "LifeSupport"][..],
        &["Cooling", "Fabrication", "LifeSupport", "Cooling"],
        // Construction isn't online.
        &["Cooling", "Fabrication", "LifeSupport", "Construction"],
    ] {
        assert_eq!(load(order).unwrap_err(), LoadError::Unreadable);
    }
}

#[test]
fn a_save_with_more_crew_at_work_than_aboard_is_reported_as_unreadable() {
    let online = json!({ "Online": { "level": 1, "crew": 1, "power_limit": 100 } });
    let text = save_in_play_with(&[
        ("/station/headcount", json!(2)),
        (
            "/station/services",
            json!({
                "Fabrication": { "Online": { "level": 1, "crew": 2, "power_limit": 100 } },
                "Cooling": online,
            }),
        ),
    ]);

    assert_eq!(Station::load(&text).unwrap_err(), LoadError::Unreadable);
}

#[test]
fn an_arrival_further_off_than_any_is_now_comes_as_soon_as_one_can() {
    // Earlier builds had crew take up to 30 seconds to arrive.
    let services = json!({
        "Fabrication": "Offered",
        "LifeSupport": { "Online": { "level": 1, "crew": 1, "power_limit": 100 } },
    });
    let load = |seconds: u64| {
        let text = save_in_play_with(&[
            ("/station/services", services.clone()),
            ("/station/headcount", json!(2)),
            (
                "/station/next_arrival_in",
                json!({ "secs": seconds, "nanos": 0 }),
            ),
        ]);
        Station::load(&text).unwrap().view().crew.next_arrival
    };

    let latest = load(30).unwrap();

    assert!(latest < Duration::from_secs(30));
    assert_eq!(load(20).unwrap(), latest);
    assert_eq!(load(5), Some(Duration::from_secs(5)));
}

/// [`SAVE_IN_PLAY`] with some of its values replaced, each named by its JSON pointer.
fn save_in_play_with(changes: &[(&str, Value)]) -> String {
    let mut save: Value = serde_json::from_str(SAVE_IN_PLAY).unwrap();
    for (field, value) in changes {
        *save.pointer_mut(field).unwrap() = value.clone();
    }
    save.to_string()
}

#[test]
fn a_new_station_can_be_saved_and_resumed() {
    let station = Station::new("Long Patience");

    assert_eq!(
        Station::load(&station.save()).unwrap().view(),
        station.view()
    );
}

#[test]
fn a_station_as_large_as_a_save_can_hold_can_still_be_saved() {
    // The highest count that a save may have. Enough of the crew run life support for it to have
    // room for more.
    let highest = 1_u64 << 53;
    let online = |crew: u64, limit: u8| json!({ "Online": { "level": highest, "crew": crew, "power_limit": limit } });
    let mut station = Station::load(&save_in_play_with(&[
        ("/station/headcount", json!(highest)),
        ("/station/materials", json!(f64::MAX)),
        ("/station/reactor/level", json!(highest)),
        (
            "/station/services",
            json!({
                "Fabrication": online(0, 0),
                "Cooling": online(highest / 2, 100),
                "LifeSupport": online(highest / 2, 100),
            }),
        ),
    ]))
    .unwrap();

    for part in [
        Part::Reactor,
        Part::Service(FABRICATION),
        Part::Service(Service::Cooling),
        Part::Service(Service::LifeSupport),
    ] {
        let before = station.view();
        assert_eq!(upgrade(&mut station, part), Err(Refusal::HighestLevel));
        assert_eq!(station.view(), before);
    }
    station.advance(Duration::from_secs(120));

    assert!(station.view().crew.room > highest as f64);
    assert_eq!(
        Station::load(&station.save()).unwrap().view(),
        station.view()
    );
}
