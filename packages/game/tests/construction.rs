//! The service that builds a new station, from its offer to the end of its last stage.

mod common;

use std::{collections::BTreeSet, time::Duration};

use game::{
    Action, AutomationView, Cause, Event, Part, Refusal, Service, ServiceCondition, Stage,
    StageCondition, StageView, Station,
};

use common::{
    assert_close, assign, bring_online, building, crew_needed, current_stage, limit_power,
    operation, ready_to_build, remove, settle, staff_fully, stage_progress, upgrade,
    with_everything_online, with_materials, with_stage_started, GROWING_BEFORE_CONSTRUCTION,
    LARGE_BEFORE_CONSTRUCTION, SERVICES,
};

const CONSTRUCTION: Service = Service::Construction;

const MINUTE: Duration = Duration::from_secs(60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

fn start_stage(station: &mut Station) -> Result<(), Refusal> {
    station.apply(Action::StartStage)
}

fn condition(station: &Station) -> Option<ServiceCondition> {
    let view = station.view();
    view.service(CONSTRUCTION)
        .map(|service| service.condition.clone())
}

fn time_left(station: &Station) -> Option<Duration> {
    match current_stage(station).condition {
        StageCondition::UnderWay { time_left, .. } => time_left,
        other => panic!("{other:?} is not under way"),
    }
}

/// How much of the stage gets done in this time.
fn done_in(station: &mut Station, time: Duration) -> f64 {
    let before = stage_progress(station);
    station.advance(time);
    stage_progress(station) - before
}

/// The first stage has been finished, and nothing has happened since.
fn with_stage_finished() -> Station {
    let mut station = building();
    station.take_events();
    finish_stage(&mut station);
    station
}

/// Waits until the stage under way is finished, which it must have the crew and power for.
fn finish_stage(station: &mut Station) {
    while matches!(condition(station), Some(ServiceCondition::Online(_))) {
        let left = time_left(station).expect("the work has stopped");
        station.advance(left.max(Duration::from_secs(1)));
    }
}

/// Starts the next stage with as many crew as it can be given.
fn start_next_stage(station: &Station) -> Station {
    let mut station = with_materials(station, 1e12);
    start_stage(&mut station).unwrap();
    assign(&mut station, CONSTRUCTION, u64::MAX).unwrap();
    station
}

/// Every stage has been finished, and nothing has happened since.
fn with_every_stage_finished() -> Station {
    let mut station = with_stage_finished();
    while station.view().construction.unwrap().current().is_some() {
        station = start_next_stage(&station);
        station.take_events();
        finish_stage(&mut station);
    }
    station
}

#[test]
fn construction_is_offered_once_enough_crew_have_arrived_and_not_before() {
    let mut station = Station::load(GROWING_BEFORE_CONSTRUCTION).unwrap();
    let before = station.view();
    assert_eq!(before.service(CONSTRUCTION), None);
    assert_eq!(before.construction, None);
    for refused in [
        bring_online(&mut station, CONSTRUCTION),
        start_stage(&mut station),
    ] {
        assert_eq!(refused, Err(Refusal::NotOffered));
    }
    assert_eq!(station.view(), before);

    let mut station = with_materials(&station, 1e12);
    let mut headcount = before.crew.headcount;
    while condition(&station).is_none() {
        for part in [Service::LifeSupport, Service::Cooling].map(Part::Service) {
            upgrade(&mut station, part).unwrap();
        }
        upgrade(&mut station, Part::Reactor).unwrap();
        assert_eq!(condition(&station), None, "offered before anyone arrived");
        station.take_events();
        station.advance(MINUTE);
        assert!(station.view().crew.headcount > headcount, "nobody arrived");
        headcount = station.view().crew.headcount;
    }

    assert_eq!(condition(&station), Some(ServiceCondition::Offered));
    assert!(station
        .take_events()
        .contains(&Event::Offered(CONSTRUCTION)));
    assert!(station.view().log[0].contains("found Construction"));
}

#[test]
fn a_station_saved_with_enough_crew_is_offered_construction_when_it_is_loaded() {
    let station = Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap();

    assert_eq!(condition(&station), Some(ServiceCondition::Offered));
}

#[test]
fn the_offer_is_never_taken_back() {
    let large = Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap();
    let small = Station::load(GROWING_BEFORE_CONSTRUCTION).unwrap();
    let mut save: serde_json::Value = serde_json::from_str(&small.save()).unwrap();
    save["station"]["services"]["Construction"] = "Offered".into();

    // The threshold may be raised after a station was made the offer.
    for mut station in [large, Station::load(&save.to_string()).unwrap()] {
        station.advance(DAY);
        let resumed = Station::load(&station.save()).unwrap();
        assert_eq!(condition(&resumed), Some(ServiceCondition::Offered));
    }
}

#[test]
fn construction_is_brought_online_for_free_and_needs_nothing_until_a_stage_starts() {
    let mut station = Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap();
    assert_eq!(start_stage(&mut station), Err(Refusal::NotOnline));
    let before = station.view();

    bring_online(&mut station, CONSTRUCTION).unwrap();

    let after = station.view();
    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
    assert_eq!(after.materials, before.materials);
    assert_eq!(after.power, before.power);
    assert_eq!(after.crew, before.crew);
    assert_eq!(after.balance, before.balance);
    assert_eq!(after.headline, before.headline);
    assert!(after.log[0].contains("Construction is online"));
    let service = after.service(CONSTRUCTION).unwrap();
    assert_eq!((service.power_needed, service.crew_needed), (0.0, 0));
}

#[test]
fn a_stage_says_what_it_takes_and_what_is_missing_before_it_is_started() {
    let mut station = ready_to_build();
    let stage = current_stage(&station);
    assert_eq!(stage.stage, Stage::Frame);
    assert!(stage.power_needed > 0.0 && stage.crew_needed > 0);
    assert!(stage.duration > Duration::ZERO);
    let cost = stage.cost[0].amount;
    let missing = |station: &Station| match current_stage(station).condition {
        StageCondition::Next { missing } => missing,
        other => panic!("{other:?} can't be started"),
    };
    assert_eq!(missing(&station), []);

    let mut poor = with_materials(&station, cost - 5.0);
    let before = poor.view();
    assert_eq!(missing(&poor)[0].amount, 5.0);
    assert_eq!(start_stage(&mut poor), Err(Refusal::Unaffordable));
    assert_eq!(poor.view(), before);

    station = with_materials(&station, cost + 5.0);
    start_stage(&mut station).unwrap();

    let view = station.view();
    assert_eq!(view.materials.stock, 5.0);
    assert!(view.log[0].contains("frame has begun"));
    let service = view.service(CONSTRUCTION).unwrap();
    assert_eq!(service.power_needed, stage.power_needed);
    assert_eq!(service.crew_needed, stage.crew_needed);
}

#[test]
fn starting_takes_nothing_but_the_materials() {
    let mut station = Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap();
    bring_online(&mut station, CONSTRUCTION).unwrap();
    let stage = current_stage(&station);
    let mut station = with_materials(&station, stage.cost[0].amount);
    let view = station.view();
    assert!(view.crew.unassigned < stage.crew_needed);
    assert!(view.power.spare < stage.power_needed);

    start_stage(&mut station).unwrap();

    assert_eq!(stage_progress(&station), 0.0);
}

#[test]
fn a_stage_cannot_be_started_while_one_is_under_way() {
    let mut station = building();
    station.advance(MINUTE);
    let before = station.view();

    assert_eq!(start_stage(&mut station), Err(Refusal::StageUnderWay));

    assert_eq!(station.view(), before);
}

#[test]
fn progress_follows_efficiency() {
    let mut full = building();
    let mut half = with_stage_started();
    let crew = crew_needed(&half, CONSTRUCTION) / 2;
    assign(&mut half, CONSTRUCTION, crew).unwrap();
    let efficiency = operation(&half, CONSTRUCTION).efficiency;
    assert!(efficiency > 0.0 && efficiency < 1.0);
    let duration = current_stage(&full).duration;
    assert_eq!(time_left(&full), Some(duration));
    assert_close(
        time_left(&half).unwrap().as_secs_f64() * efficiency,
        duration.as_secs_f64(),
    );

    let done = done_in(&mut full, 10 * MINUTE);

    assert_close(done, (10 * MINUTE).div_duration_f64(duration));
    assert_close(done_in(&mut half, 10 * MINUTE), done * efficiency);
    assert_close(
        (time_left(&full).unwrap() + 10 * MINUTE).as_secs_f64(),
        duration.as_secs_f64(),
    );
}

#[test]
fn taking_away_the_crew_or_the_power_pauses_the_work_without_undoing_any() {
    let mut station = building();
    station.advance(10 * MINUTE);
    let done = stage_progress(&station);
    assert!(done > 0.0);

    let mut without_crew = station.clone();
    remove(&mut without_crew, CONSTRUCTION, u64::MAX).unwrap();
    let mut without_power = station.clone();
    limit_power(&mut without_power, CONSTRUCTION, 0).unwrap();
    assert_eq!(
        operation(&without_crew, CONSTRUCTION).cause,
        Some(Cause::Crew)
    );
    assert_eq!(
        operation(&without_power, CONSTRUCTION).cause,
        Some(Cause::PowerLimit)
    );
    assert_eq!(operation(&without_power, CONSTRUCTION).power_drawn, 0.0);
    for paused in [&mut without_crew, &mut without_power] {
        assert_eq!(time_left(paused), None);
        paused.advance(DAY);
        assert_eq!(stage_progress(paused), done);
    }

    staff_fully(&mut without_crew, CONSTRUCTION);
    limit_power(&mut without_power, CONSTRUCTION, 100).unwrap();
    for resumed in [&mut without_crew, &mut without_power] {
        assert!(done_in(resumed, MINUTE) > 0.0);
    }
}

#[test]
fn construction_takes_crew_only_up_to_what_the_stage_needs() {
    let mut station = ready_to_build();
    let unassigned = station.view().crew.unassigned;
    assert_eq!(
        assign(&mut station, CONSTRUCTION, 1),
        Err(Refusal::FullyStaffed)
    );
    assert_eq!(
        remove(&mut station, CONSTRUCTION, 1),
        Err(Refusal::NobodyAssigned)
    );

    start_stage(&mut station).unwrap();
    assign(&mut station, CONSTRUCTION, u64::MAX).unwrap();

    let needed = crew_needed(&station, CONSTRUCTION);
    assert_eq!(operation(&station, CONSTRUCTION).crew, needed);
    assert_eq!(station.view().crew.unassigned, unassigned - needed);
}

#[test]
fn a_stage_under_way_counts_towards_balance_and_can_be_the_headline() {
    let mut station = building();
    assert_eq!(station.view().balance.unwrap().level, 1.0);

    remove(&mut station, CONSTRUCTION, u64::MAX).unwrap();

    let view = station.view();
    assert_close(view.balance.unwrap().level, 3.0 / 4.0);
    assert!(view.headline.contains("Construction"), "{}", view.headline);
    assert!(view.headline.contains("needs crew"), "{}", view.headline);
}

#[test]
fn a_finished_stage_gives_back_its_crew_and_power() {
    let before = building();
    let station = with_stage_finished();

    let (before, after) = (before.view(), station.view());
    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
    let stages = after.construction.as_ref().unwrap();
    assert_eq!(stages.stages[0].condition, StageCondition::Finished);
    assert!(before.crew.unassigned < after.crew.unassigned);
    assert!(before.power.wanted > after.power.wanted);
    assert_eq!(after.balance.unwrap().level, 1.0);
    assert!(after.log[0].contains("frame is finished"));
    assert!(station
        .clone()
        .take_events()
        .contains(&Event::StageFinished(Stage::Frame)));
}

#[test]
fn a_power_limit_no_longer_counts_once_the_stage_is_finished() {
    let mut station = building();
    limit_power(&mut station, CONSTRUCTION, 50).unwrap();
    assert!(station.view().balance.unwrap().level < 1.0);

    station.advance(3 * DAY);

    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
    assert_eq!(station.view().balance.unwrap().level, 1.0);
}

#[test]
fn the_stages_come_in_order_and_each_needs_more_than_the_last() {
    let stages = ready_to_build().view().construction.unwrap().stages;

    assert_eq!(
        stages.iter().map(|stage| stage.stage).collect::<Vec<_>>(),
        [
            Stage::Frame,
            Stage::Reactor,
            Stage::LifeSupport,
            Stage::Fabrication
        ]
    );
    for pair in stages.windows(2) {
        let [earlier, later] = pair else {
            unreachable!()
        };
        assert!(earlier.cost[0].amount < later.cost[0].amount);
        assert!(earlier.crew_needed < later.crew_needed);
        assert!(earlier.power_needed < later.power_needed);
        assert!(earlier.duration < later.duration);
    }
}

#[test]
fn only_the_first_unfinished_stage_can_be_next_or_under_way() {
    let mut station = ready_to_build();
    for number in 1..=4 {
        let stages = |station: &Station| station.view().construction.unwrap().stages;
        let around = |stages: &[StageView]| {
            stages[..number - 1]
                .iter()
                .all(|stage| stage.condition == StageCondition::Finished)
                && stages[number..]
                    .iter()
                    .all(|stage| stage.condition == StageCondition::Later)
        };
        assert_eq!(current_stage(&station).number, number);
        assert!(matches!(
            stages(&station)[number - 1].condition,
            StageCondition::Next { .. }
        ));
        assert!(around(&stages(&station)));

        station = start_next_stage(&station);
        assert_eq!(current_stage(&station).number, number);
        assert!(matches!(
            stages(&station)[number - 1].condition,
            StageCondition::UnderWay { .. }
        ));
        assert!(around(&stages(&station)));

        finish_stage(&mut station);
    }
}

#[test]
fn every_stage_is_logged_when_it_starts_and_when_it_finishes() {
    let mut station = ready_to_build();
    let mut lines = BTreeSet::new();
    for stage in [
        Stage::Frame,
        Stage::Reactor,
        Stage::LifeSupport,
        Stage::Fabrication,
    ] {
        station = start_next_stage(&station);
        let name = stage.name().to_lowercase();
        let started = station.view().log[0].clone();
        assert!(started.contains(&name), "{started}");
        station.take_events();

        finish_stage(&mut station);
        assert!(station.take_events().contains(&Event::StageFinished(stage)));
        // The crew it gives back can end a shortage at the same moment.
        let finished = station
            .view()
            .log
            .into_iter()
            .find(|line| line.contains(&name) && line.contains("finished"));
        assert!(lines.insert(started) && lines.insert(finished.unwrap()));
    }
    assert!(station
        .view()
        .log
        .iter()
        .any(|line| line.contains("The new station is ready")));
}

#[test]
fn a_finished_stage_never_starts_the_next_however_long_the_player_is_away() {
    let mut station = with_materials(&building(), 1e12);

    let absence = station.advance_through_absence(30 * DAY).unwrap();

    assert_eq!(absence.stage_finished, Some(Stage::Frame));
    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
    let next = current_stage(&station);
    assert_eq!(next.stage, Stage::Reactor);
    assert_eq!(next.condition, StageCondition::Next { missing: vec![] });
    assert!(station.view().materials.stock >= 1e12);
}

#[test]
fn a_later_stage_that_finishes_during_an_absence_is_reported_by_name() {
    let mut station = start_next_stage(&with_stage_finished());

    let absence = station.advance_through_absence(30 * DAY).unwrap();

    assert_eq!(absence.stage_finished, Some(Stage::Reactor));
}

#[test]
fn the_power_limit_is_kept_from_one_stage_to_the_next() {
    let mut station = building();
    limit_power(&mut station, CONSTRUCTION, 70).unwrap();
    finish_stage(&mut station);

    let station = start_next_stage(&Station::load(&station.save()).unwrap());

    assert_eq!(operation(&station, CONSTRUCTION).power_limit.percent(), 70);
}

#[test]
fn nothing_can_be_started_after_the_last_stage() {
    let mut station = with_every_stage_finished();
    let before = station.view();

    assert_eq!(start_stage(&mut station), Err(Refusal::NoStageLeft));

    assert_eq!(station.view(), before);
    assert_eq!(before.construction.unwrap().current(), None);
    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
}

#[test]
fn construction_cannot_be_upgraded() {
    for mut station in [
        ready_to_build(),
        building(),
        with_stage_finished(),
        with_every_stage_finished(),
    ] {
        let before = station.view();

        assert_eq!(
            upgrade(&mut station, Part::Service(CONSTRUCTION)),
            Err(Refusal::NotUpgradable)
        );

        assert_eq!(station.view(), before);
    }
}

#[test]
fn the_first_full_balance_does_not_wait_for_construction() {
    let mut save: serde_json::Value =
        serde_json::from_str(&with_everything_online().save()).unwrap();
    let log = save["station"]["log"].as_array_mut().unwrap();
    log.retain(|event| event != "FirstFullBalance" && event != "AutomationOffered");
    save["station"]["automation"] = "NotOffered".into();
    save["station"]["services"]["Construction"] =
        serde_json::json!({ "Online": { "level": 1, "crew": 0, "power_limit": 0 } });
    save["station"]["construction"] =
        serde_json::json!({ "stages_finished": 0, "worked": { "secs": 0, "nanos": 0 } });
    let mut station = Station::load(&save.to_string()).unwrap();
    assert_eq!(operation(&station, CONSTRUCTION).efficiency, 0.0);

    settle(&mut station);

    assert!(station.take_events().contains(&Event::FirstFullBalance));
}

#[test]
fn automation_leaves_construction_to_the_player() {
    let mut station = building();
    let crew_at = |station: &Station, service| operation(station, service).crew;
    let needed = crew_needed(&station, CONSTRUCTION);
    station
        .apply(Action::SwitchAutomation { is_on: true })
        .unwrap();

    remove(&mut station, CONSTRUCTION, 1).unwrap();
    settle(&mut station);
    assert_eq!(crew_at(&station, CONSTRUCTION), needed - 1);
    assign(&mut station, CONSTRUCTION, 1).unwrap();

    // The other services soon need more than are left.
    for _ in 0..20 {
        upgrade(&mut station, Part::Service(Service::Fabrication)).unwrap();
    }
    assert_eq!(crew_at(&station, CONSTRUCTION), needed);
    assert_eq!(station.view().crew.unassigned, 0);

    let order = |station: &Station| match station.view().automation {
        Some(AutomationView::Bought { order, .. }) => order,
        other => panic!("{other:?} has no order"),
    };
    assert!(SERVICES
        .iter()
        .all(|service| order(&station).contains(service)));
    for action in [
        Action::StaffEarlier {
            service: CONSTRUCTION,
        },
        Action::StaffLater {
            service: CONSTRUCTION,
        },
    ] {
        assert!(station.apply(action).is_err());
    }

    // Its crew go where they are needed once the stage is finished.
    let short = crew_at(&station, Service::Fabrication);
    while condition(&station) != Some(ServiceCondition::Waiting) {
        station.advance(10 * MINUTE);
    }
    assert!(crew_at(&station, Service::Fabrication) > short);
}

#[test]
fn a_stage_that_finishes_during_an_absence_is_reported() {
    let mut station = building();
    let duration = current_stage(&station).duration;

    let first = station.advance_through_absence(duration / 2).unwrap();
    assert_eq!(first.stage_finished, None);
    let second = station.advance_through_absence(duration).unwrap();
    assert_eq!(second.stage_finished, Some(Stage::Frame));
    let third = station.advance_through_absence(duration).unwrap();
    assert_eq!(third.stage_finished, None);

    // Absences the player hasn't seen yet are told as one.
    let all = first.and(second).and(third);
    assert_eq!(all.stage_finished, Some(Stage::Frame));
}

#[test]
fn a_stage_finishes_at_the_same_moment_however_time_is_divided() {
    let mut station = building();
    remove(&mut station, CONSTRUCTION, 7).unwrap();
    let left = time_left(&station).unwrap();
    let mut in_pieces = station.clone();

    // Up to the last moments of the stage in one go and in many.
    let nearly = left - Duration::from_secs(1);
    station.advance(nearly);
    let mut passed = Duration::ZERO;
    while passed < nearly {
        let piece = Duration::from_millis(12_345).min(nearly - passed);
        in_pieces.advance(piece);
        passed += piece;
    }

    for _ in 0..20 {
        assert_eq!(in_pieces.view().construction, station.view().construction);
        in_pieces.advance(Duration::from_millis(100));
        station.advance(Duration::from_millis(100));
    }
    assert_eq!(condition(&station), Some(ServiceCondition::Waiting));
}

#[test]
fn construction_can_be_saved_and_resumed_in_every_state() {
    let mut part_way = building();
    limit_power(&mut part_way, CONSTRUCTION, 70).unwrap();
    part_way.advance(Duration::from_millis(1_234_567));
    for mut left in [
        Station::load(LARGE_BEFORE_CONSTRUCTION).unwrap(),
        ready_to_build(),
        with_stage_started(),
        part_way,
        with_stage_finished(),
        start_next_stage(&with_stage_finished()),
        with_every_stage_finished(),
    ] {
        let mut resumed = Station::load(&left.save()).unwrap();

        assert_eq!(resumed.view(), left.view());
        for station in [&mut left, &mut resumed] {
            station.advance(10 * MINUTE);
        }
        assert_eq!(resumed.view(), left.view());
    }
}

#[test]
fn a_save_describing_an_impossible_build_is_reported_as_unreadable() {
    let possible = |station: &Station, changes: &[(&str, serde_json::Value)]| {
        let mut save: serde_json::Value = serde_json::from_str(&station.save()).unwrap();
        for (field, value) in changes {
            *save.pointer_mut(field).unwrap() = value.clone();
        }
        match Station::load(&save.to_string()) {
            Ok(_) => true,
            Err(error) => {
                assert_eq!(error, game::LoadError::Unreadable);
                false
            }
        }
    };
    let time = |secs: u64| serde_json::json!({ "secs": secs, "nanos": 0 });
    const FINISHED: &str = "/station/construction/stages_finished";
    const WORKED: &str = "/station/construction/worked";
    const SERVICE: &str = "/station/services/Construction";
    const CREW: &str = "/station/services/Construction/Online/crew";
    const LEVEL: &str = "/station/services/Construction/Online/level";

    let station = building();
    let duration = current_stage(&station).duration.as_secs();
    let needed = crew_needed(&station, CONSTRUCTION);
    assert!(possible(&station, &[(WORKED, time(duration - 1))]));
    for change in [
        // It would have been finished.
        (WORKED, time(duration)),
        (WORKED, time(u64::MAX)),
        (WORKED, (-1).into()),
        // Nobody works between stages.
        (WORKED, serde_json::Value::Null),
        // There aren't this many stages.
        (FINISHED, 99.into()),
        (CREW, (needed + 1).into()),
        (LEVEL, 2.into()),
        // Nothing can be built before it is online.
        (SERVICE, "Offered".into()),
    ] {
        assert!(
            !possible(&station, std::slice::from_ref(&change)),
            "{change:?}"
        );
    }

    // The second stage needs more crew, and takes longer.
    let second = [
        (FINISHED, 1.into()),
        ("/station/headcount", 1_000.into()),
        (CREW, (needed + 1).into()),
        (WORKED, time(duration)),
    ];
    assert!(possible(&station, &second));

    let finished = with_every_stage_finished();
    assert!(possible(&finished, &[]));
    for change in [
        (FINISHED, 99.into()),
        (CREW, 1.into()),
        (SERVICE, "Offered".into()),
    ] {
        assert!(
            !possible(&finished, std::slice::from_ref(&change)),
            "{change:?}"
        );
    }
    // There is no stage to work on.
    assert!(!possible(&finished, &[(WORKED, time(0))]));
}
