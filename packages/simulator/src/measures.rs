//! What the looks of one game say about how it feels to play.

use std::time::Duration;

use game::Part;
use serde::{Deserialize, Serialize};

use crate::{
    game_play::Look,
    prospects::{Purchase, PARTS},
};

/// The report looks this one up to compare players.
pub(crate) const MATERIALS_MADE: &str = "Materials made";

/// Growth smaller than this share can't be felt, so it doesn't end a stall.
const NOTICEABLE_GROWTH: f64 = 0.01;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// From 0 to 1.
    Share(f64),
    Seconds(u64),
    /// It was still going on when the measuring stopped.
    AtLeastSeconds(u64),
    Count(u64),
    Amount(f64),
    Text(String),
    /// There was nothing to measure.
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    pub name: String,
    pub value: Value,
}

/// Measures the looks from the start of a game. The ones that matter most come first.
pub fn measures(looks: &[Look]) -> Vec<Measure> {
    let measure = |name: &str, value| Measure {
        name: name.to_owned(),
        value,
    };
    let (typical_doubling, slowest_doubling) = doublings(looks);
    let upgrades: u64 = looks.iter().flat_map(|look| look.bought).sum();
    let crew: u64 = looks.iter().map(|look| look.presses.crew).sum();
    let power: u64 = looks.iter().map(|look| look.presses.power).sum();
    let for_each_upgrade = |presses: u64| match upgrades {
        0 => Value::Nothing,
        _ => Value::Amount(presses as f64 / upgrades as f64),
    };
    vec![
        measure("Time with two or more sensible purchases", choice(looks)),
        measure(
            "Longest wait with nothing sensible affordable",
            longest_wait(looks),
        ),
        measure("Time with only one sensible purchase", only_choice(looks)),
        measure("Bottleneck moves", bottleneck_moves(looks)),
        measure("Most bought upgrade", most_bought(looks)),
        measure("Typical time for Materials/s to double", typical_doubling),
        measure("Slowest doubling", slowest_doubling),
        measure("Longest stall in Materials/s", longest_stall(looks)),
        measure("Crew clicks for each upgrade", for_each_upgrade(crew)),
        measure("Power clicks for each upgrade", for_each_upgrade(power)),
        measure("Upgrades bought", Value::Count(upgrades)),
        measure(
            MATERIALS_MADE,
            looks
                .last()
                .map_or(Value::Nothing, |look| Value::Amount(look.made)),
        ),
    ]
}

/// The looks that a player was there for and that were judged, with what there was to decide.
fn decisions(looks: &[Look]) -> impl Iterator<Item = (&Look, &crate::Choice)> {
    looks
        .iter()
        .filter(|look| look.is_watching)
        .filter_map(|look| Some((look, look.choice.as_ref()?)))
}

fn seconds_watched(looks: &[Look]) -> f64 {
    decisions(looks)
        .map(|(look, _)| look.lasts.as_secs_f64())
        .sum()
}

fn share_of_watched(looks: &[Look], counts: impl Fn(&crate::Choice) -> bool) -> Option<f64> {
    let watched = seconds_watched(looks);
    let counted: f64 = decisions(looks)
        .filter(|(_, choice)| counts(choice))
        .map(|(look, _)| look.lasts.as_secs_f64())
        .sum();
    (watched > 0.0).then_some(counted / watched)
}

fn choice(looks: &[Look]) -> Value {
    share_of_watched(looks, |choice| choice.sensible.len() >= 2)
        .map_or(Value::Nothing, Value::Share)
}

/// Names the part that was most often the only one worth buying, since that is what makes the
/// others pointless.
fn only_choice(looks: &[Look]) -> Value {
    // A stage is never the only one, since there is always an upgrade worth buying.
    let only =
        |part| share_of_watched(looks, |choice| choice.sensible == [Purchase::Upgrade(part)]);
    let shares: Option<Vec<(f64, Part)>> = PARTS
        .into_iter()
        .map(|part| Some((only(part)?, part)))
        .collect();
    let Some(shares) = shares else {
        return Value::Nothing;
    };
    let total: f64 = shares.iter().map(|(share, _)| share).sum();
    let (most, part) = shares
        .into_iter()
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("there are parts");
    Value::Text(if total == 0.0 {
        "0%".to_owned()
    } else {
        format!(
            "{:.0}% ({} {:.0}%)",
            total * 100.0,
            part_name(part),
            most * 100.0
        )
    })
}

/// A wait ends when something sensible becomes affordable, or is bought, or the player leaves.
fn longest_wait(looks: &[Look]) -> Value {
    if seconds_watched(looks) == 0.0 {
        return Value::Nothing;
    }
    let (mut longest, mut current) = (Duration::ZERO, Duration::ZERO);
    for look in looks {
        let waits = look.is_watching
            && look
                .choice
                .as_ref()
                .is_some_and(|choice| !choice.can_afford_one);
        if !waits || look.bought != [0; 4] || look.started_stage {
            current = Duration::ZERO;
        }
        if waits {
            current += look.lasts;
        }
        longest = longest.max(current);
    }
    Value::Seconds(longest.as_secs())
}

fn bottleneck_moves(looks: &[Look]) -> Value {
    let mut bottlenecks: Vec<Part> = looks
        .iter()
        .filter_map(|look| Some(look.choice.as_ref()?.bottleneck))
        .collect();
    if bottlenecks.is_empty() {
        return Value::Nothing;
    }
    bottlenecks.dedup();
    Value::Count(bottlenecks.len() as u64 - 1)
}

fn most_bought(looks: &[Look]) -> Value {
    let bought: [u64; 4] =
        std::array::from_fn(|index| looks.iter().map(|look| look.bought[index]).sum());
    let total: u64 = bought.iter().sum();
    if total == 0 {
        return Value::Nothing;
    }
    let (count, part) = bought
        .into_iter()
        .zip(PARTS)
        .max_by_key(|&(count, _)| count)
        .expect("there are parts");
    Value::Text(format!(
        "{} {:.0}%",
        part_name(part),
        count as f64 / total as f64 * 100.0
    ))
}

/// When the highest rate so far grew noticeably, and what it grew to.
pub(crate) fn growth(looks: &[Look]) -> Vec<(Duration, f64)> {
    let mut growth: Vec<(Duration, f64)> = Vec::new();
    for look in looks {
        let highest = growth.last().map_or(0.0, |&(_, rate)| rate);
        if look.rate > highest * (1.0 + NOTICEABLE_GROWTH) {
            growth.push((look.at + look.lasts, look.rate));
        }
    }
    growth
}

fn end(looks: &[Look]) -> Duration {
    looks
        .last()
        .map_or(Duration::ZERO, |look| look.at + look.lasts)
}

fn seconds(length: Duration, is_over: bool) -> Value {
    if is_over {
        Value::Seconds(length.as_secs())
    } else {
        Value::AtLeastSeconds(length.as_secs())
    }
}

/// The typical and the slowest time for the highest rate so far to double.
fn doublings(looks: &[Look]) -> (Value, Value) {
    let growth = growth(looks);
    let Some(&(mut since, mut from)) = growth.first() else {
        return (Value::Nothing, Value::Nothing);
    };
    let mut lengths = Vec::new();
    for &(at, rate) in &growth {
        // One upgrade can more than double it early on.
        if rate >= from * 2.0 {
            lengths.push(at - since);
            (since, from) = (at, rate);
        }
    }
    lengths.sort();
    let typical = lengths
        .get(lengths.len() / 2)
        .map_or(Value::Nothing, |length| Value::Seconds(length.as_secs()));
    let unfinished = end(looks) - since;
    let slowest = lengths.last().copied().unwrap_or_default();
    (
        typical,
        seconds(slowest.max(unfinished), slowest >= unfinished),
    )
}

fn longest_stall(looks: &[Look]) -> Value {
    let growth = growth(looks);
    let Some(&(last, _)) = growth.last() else {
        return Value::Nothing;
    };
    let longest = growth
        .windows(2)
        .map(|pair| pair[1].0 - pair[0].0)
        .max()
        .unwrap_or_default();
    let unfinished = end(looks) - last;
    seconds(longest.max(unfinished), longest >= unfinished)
}

pub(crate) fn part_name(part: Part) -> &'static str {
    match part {
        Part::Reactor => "Reactor",
        Part::Service(service) => service.name(),
    }
}
