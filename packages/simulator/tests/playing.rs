//! The simulated players can play the game as it is now. These say nothing about how fast it should
//! go, since the report only informs.

use std::{sync::LazyLock, time::Duration};

use game::{Action, Stage, Station};
use simulator::{
    comparison, match_save, measure, play, summary, Careless, CheckIn, Eager, Look, Milestone,
    Planner, Player, Prospects, Report, Value,
};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(3_600);

fn played(player: &mut dyn Player, length: Duration, judges_purchases: bool) -> Vec<Look> {
    play(
        &mut Station::new("Long Patience"),
        player,
        &mut Prospects::default(),
        length,
        judges_purchases,
    )
}

/// Measured once for every test that only needs a report.
fn first_period() -> &'static Report {
    static REPORT: LazyLock<Report> = LazyLock::new(|| measure(1));
    &REPORT
}

fn assert_grows_every_part(looks: &[Look]) {
    let last = looks.last().unwrap();
    let reached = looks
        .iter()
        .any(|look| look.reached.contains(&Milestone::FullBalance));
    assert!(reached, "{last:?}");
    assert!(last.reached.contains(&Milestone::Automation), "{last:?}");
    assert!(last.levels.iter().all(|&level| level >= 2), "{last:?}");
}

#[test]
fn attentive_players_balance_the_station_and_grow_every_part() {
    assert_grows_every_part(&played(&mut Planner::default(), HOUR * 2, false));
    assert_grows_every_part(&played(&mut Eager::default(), HOUR * 2, false));
}

/// The planner's own station from just before it could build anything, which saves playing up to
/// there.
fn large_station() -> Station {
    let save = include_str!("../../game/tests/saves/version_5/before_construction/large.json");
    Station::load(save).unwrap()
}

fn assert_builds_and_launches(player: &mut dyn Player) {
    let mut station = large_station();
    let prospects = &mut Prospects::default();
    let mut looks: Vec<Look> = Vec::new();
    // Day by day, so that the test ends soon after the launch.
    for _ in 0..5 {
        let is_launched = |look: &Look| look.reached.contains(&Milestone::Launch);
        if looks.last().is_some_and(is_launched) {
            break;
        }
        looks.extend(play(&mut station, player, prospects, HOUR * 24, false));
    }

    let steps = [
        Milestone::Construction,
        Milestone::Finished(Stage::Frame),
        Milestone::Finished(Stage::Reactor),
        Milestone::Finished(Stage::LifeSupport),
        Milestone::Finished(Stage::Fabrication),
        Milestone::Launch,
    ]
    .map(|milestone| {
        let look = looks
            .iter()
            .position(|look| look.reached.contains(&milestone));
        look.unwrap_or_else(|| panic!("never reached {milestone:?}"))
    });
    assert!(steps.is_sorted(), "{steps:?}");

    let started: Vec<&Look> = looks.iter().filter(|look| look.started_stage).collect();
    assert_eq!(started.len(), 4);
    assert!(started.iter().all(|look| look.is_watching));
    assert!(
        started.is_sorted_by(|before, after| before.crew < after.crew),
        "the station didn't grow between stages"
    );
}

#[test]
fn a_planner_builds_and_launches() {
    assert_builds_and_launches(&mut Planner::default());
}

#[test]
fn an_eager_player_builds_and_launches() {
    assert_builds_and_launches(&mut Eager::default());
}

#[test]
fn a_player_who_checks_in_builds_and_launches() {
    assert_builds_and_launches(&mut CheckIn::default());
}

#[test]
fn a_careless_player_finds_construction_too() {
    let mut station = large_station();
    let prospects = &mut Prospects::default();
    let looks = play(&mut station, &mut Careless::new(1), prospects, HOUR, false);

    let last = looks.last().unwrap();
    assert!(last.reached.contains(&Milestone::Construction), "{last:?}");
}

/// Placing crew by hand is still possible once automation is bought.
#[test]
fn a_planner_staffs_a_stage_by_hand() {
    let mut station = large_station();
    let by_hand = Action::SwitchAutomation { is_on: false };
    station.apply(by_hand).unwrap();
    let prospects = &mut Prospects::default();
    let looks = play(
        &mut station,
        &mut Planner::default(),
        prospects,
        HOUR * 24,
        false,
    );

    let last = looks.last().unwrap();
    let frame = Milestone::Finished(Stage::Frame);
    assert!(last.reached.contains(&frame), "{last:?}");
}

/// Otherwise the players no longer understand the game, and what they measure means nothing.
#[test]
fn an_attentive_player_always_knows_something_worth_buying() {
    let looks = played(&mut Planner::default(), HOUR, true);

    for look in &looks {
        let choice = look.choice.as_ref().unwrap();
        assert!(!choice.sensible.is_empty(), "{look:?}");
    }
}

#[test]
fn a_player_who_checks_in_only_acts_during_visits() {
    let looks = played(&mut CheckIn::default(), HOUR * 24, false);

    let there: Duration = looks
        .iter()
        .filter(|look| look.is_watching)
        .map(|look| look.lasts)
        .sum();
    assert_eq!(there, MINUTE * 40);
    let away = looks.iter().filter(|look| !look.is_watching);
    for look in away {
        assert_eq!(look.bought, [0; 4]);
        assert_eq!(look.presses.crew + look.presses.power, 0);
    }
    let last_visit = looks.iter().filter(|look| look.at >= HOUR * 15);
    let bought: u64 = last_visit.flat_map(|look| look.bought).sum();
    assert!(bought > 0, "the station stopped growing");
}

#[test]
fn the_same_game_always_gives_the_same_report() {
    let first = first_period();
    let second = measure(1);

    assert_eq!(*first, second);
    assert_eq!(comparison(first, &second), summary(first));
}

#[test]
fn a_comparison_shows_both_values_of_what_changed() {
    let before = first_period();
    let mut after = before.clone();
    after.players[0].periods[0].measures[0].value = Value::Share(0.123);
    let Value::Share(share) = before.players[0].periods[0].measures[0].value else {
        panic!("the first measure is a share of the time");
    };

    let text = comparison(before, &after);

    let changed = format!("{:.0}% → **12%**", share * 100.0);
    assert!(text.contains(&changed), "{text}");
    assert_eq!(text.matches('→').count(), 1, "{text}");
}

#[test]
fn a_report_from_before_periods_had_that_name_can_be_compared() {
    let report = first_period();
    let text = serde_json::to_string(report).unwrap();
    let earlier: Report = serde_json::from_str(&text.replace("\"periods\"", "\"stages\"")).unwrap();

    assert_eq!(comparison(&earlier, report), summary(report));
}

#[test]
fn a_playtest_is_set_beside_players_who_bought_as_many_upgrades() {
    let mut station = Station::new("Long Patience");
    let mut player = Planner::default();
    let looks = play(
        &mut station,
        &mut player,
        &mut Prospects::default(),
        MINUTE * 10,
        false,
    );
    let bought: u64 = looks.last().unwrap().levels.iter().sum();

    let table = match_save(&station.save()).unwrap();

    // A planner's own save matches the planner.
    let levels = table.lines().filter(|line| line.contains("level"));
    let mut total = 0;
    for line in levels {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        assert_eq!(cells[2], cells[3], "{table}");
        total += cells[2].parse::<u64>().unwrap();
    }
    assert_eq!(total, bought);
    assert!(match_save("not a save").is_err());
}
