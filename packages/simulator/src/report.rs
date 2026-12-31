//! Every simulated player's games, measured over each period of a station's growth.

use std::{thread, time::Duration};

use game::Station;
use serde::{Deserialize, Serialize};

use crate::{
    game_play::{play, time_to_recover, Look, Milestone},
    measures::{growth, measures, Measure, Value, MATERIALS_MADE},
    player::{Careless, CheckIn, Eager, Planner, Player},
    prospects::Prospects,
};

const MINUTE: Duration = Duration::from_secs(60);

/// The parts of a game that are measured. Each starts when the station wakes.
pub const PERIODS: [(&str, Duration); 4] = [
    ("First 10 min", MINUTE.saturating_mul(10)),
    ("First 4 h", MINUTE.saturating_mul(4 * 60)),
    ("First 3 days", MINUTE.saturating_mul(3 * 24 * 60)),
    // Long enough for every attentive player to launch.
    ("First 4 days", MINUTE.saturating_mul(4 * 24 * 60)),
];

/// Enough for the worst of them to be worth reading.
const CARELESS_GAMES: u64 = 20;
/// Taking longer than this to recover is as bad as never recovering.
const PATIENCE: Duration = MINUTE.saturating_mul(12 * 60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub players: Vec<PlayerReport>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerReport {
    pub name: String,
    /// The seconds after waking at which each milestone was reached.
    pub milestones: Vec<(String, Option<u64>)>,
    /// Simulators from before new stations had stages called these stages.
    #[serde(alias = "stages")]
    pub periods: Vec<PeriodReport>,
    /// The seconds at which Materials/s grew noticeably, and what it grew to, for drawing a chart.
    pub growth: Vec<(u64, f64)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PeriodReport {
    pub name: String,
    pub measures: Vec<Measure>,
}

/// Plays and measures every game, up to and including the given number of `PERIODS`.
pub fn measure(periods: usize) -> Report {
    let periods = &PERIODS[..periods];
    let [planner, eager, check_in] = thread::scope(|scope| {
        [
            scope.spawn(|| attentive("Planner", &mut Planner::default(), periods)),
            scope.spawn(|| attentive("Eager", &mut Eager::default(), periods)),
            scope.spawn(|| attentive("Check-in", &mut CheckIn::default(), periods)),
        ]
        .map(|game| game.join().expect("the game can be played"))
    });
    let careless = careless(periods);
    let mut report = Report {
        players: vec![planner, eager, check_in, careless],
    };
    compare_with_planner(&mut report);
    report
}

fn new_station() -> Station {
    Station::new("Long Patience")
}

fn attentive(name: &str, player: &mut dyn Player, periods: &[(&str, Duration)]) -> PlayerReport {
    let length = periods.last().map_or(Duration::ZERO, |period| period.1);
    let looks = play(
        &mut new_station(),
        player,
        &mut Prospects::default(),
        length,
        true,
    );
    PlayerReport {
        name: name.to_owned(),
        milestones: Milestone::ALL
            .into_iter()
            .map(|milestone| {
                let reached = looks.iter().find(|look| look.reached.contains(&milestone));
                let at = reached.map(|look| (look.at + look.lasts).as_secs());
                (milestone.name().to_owned(), at)
            })
            .collect(),
        periods: periods
            .iter()
            .map(|&(name, length)| PeriodReport {
                name: name.to_owned(),
                measures: measures(within(&looks, length)),
            })
            .collect(),
        growth: growth(&looks)
            .into_iter()
            .map(|(at, rate)| (at.as_secs(), rate))
            .collect(),
    }
}

fn within(looks: &[Look], length: Duration) -> &[Look] {
    &looks[..looks.partition_point(|look| look.at < length)]
}

/// Many careless games. At the end of each period a planner takes over from a copy of the station.
fn careless(periods: &[(&str, Duration)]) -> PlayerReport {
    let threads = thread::available_parallelism().map_or(1, |count| count.get() as u64);
    // For each game, the Materials made and the time to recover at the end of each period.
    let games: Vec<Vec<(f64, Option<Duration>)>> = thread::scope(|scope| {
        let started: Vec<_> = (0..threads)
            .map(|first| {
                scope.spawn(move || {
                    (first..CARELESS_GAMES)
                        .step_by(threads as usize)
                        .map(|seed| careless_game(seed, periods))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        started
            .into_iter()
            .flat_map(|games| games.join().expect("the games can be played"))
            .collect()
    });
    let periods = periods.iter().enumerate().map(|(period, &(name, _))| {
        let mut made: Vec<f64> = games.iter().map(|game| game[period].0).collect();
        made.sort_by(f64::total_cmp);
        let mut recoveries: Vec<Duration> = games
            .iter()
            .map(|game| game[period].1.unwrap_or(Duration::MAX))
            .collect();
        recoveries.sort();
        let recovery = |length: Duration| {
            if length == Duration::MAX {
                Value::AtLeastSeconds(PATIENCE.as_secs())
            } else {
                Value::Seconds(length.as_secs())
            }
        };
        let measure = |name: &str, value| Measure {
            name: name.to_owned(),
            value,
        };
        PeriodReport {
            name: name.to_owned(),
            measures: vec![
                measure(
                    "Typical time to recover",
                    recovery(recoveries[recoveries.len() / 2]),
                ),
                measure(
                    "Worst time to recover",
                    recovery(recoveries[recoveries.len() - 1]),
                ),
                measure("Materials made in the worst game", Value::Amount(made[0])),
                measure(MATERIALS_MADE, Value::Amount(made[made.len() / 2])),
            ],
        }
    });
    PlayerReport {
        name: "Careless".to_owned(),
        milestones: Vec::new(),
        periods: periods.collect(),
        growth: Vec::new(),
    }
}

fn careless_game(seed: u64, periods: &[(&str, Duration)]) -> Vec<(f64, Option<Duration>)> {
    // Not shared between games, or the results would depend on how many run at once.
    let prospects = &mut Prospects::default();
    let mut station = new_station();
    let mut player = Careless::new(seed);
    let (mut played, mut made) = (Duration::ZERO, 0.0);
    let mut results = Vec::new();
    for &(_, length) in periods {
        // They play the same way at any time, so the game can go on from the period before.
        let looks = play(&mut station, &mut player, prospects, length - played, false);
        played = length;
        made += looks.last().map_or(0.0, |look| look.made);
        let recovery = time_to_recover(
            &mut station.clone(),
            &mut Planner::default(),
            prospects,
            PATIENCE,
        );
        results.push((made, recovery));
    }
    results
}

/// Adds how each player's Materials compare with the planner's, which is what good play is worth.
fn compare_with_planner(report: &mut Report) {
    let made = |player: &PlayerReport, period: usize| {
        let measures = &player.periods[period].measures;
        let found = measures.iter().find(|one| one.name == MATERIALS_MADE);
        match found.map(|measure| &measure.value) {
            Some(&Value::Amount(made)) => made,
            other => panic!("every player makes Materials, not {other:?}"),
        }
    };
    let planner = report.players[0].clone();
    for player in &mut report.players[1..] {
        for period in 0..player.periods.len() {
            let share = made(player, period) / made(&planner, period);
            player.periods[period].measures.push(Measure {
                name: "Materials made, as a share of the planner's".to_owned(),
                value: Value::Share(share),
            });
        }
    }
}
