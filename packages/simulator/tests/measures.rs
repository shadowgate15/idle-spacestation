//! What is measured from looks written by hand, so that each expected value can be checked by eye.

use std::time::Duration;

use game::{Part, Service};
use simulator::{measures, Choice, Look, Presses, Purchase, Value};

const FABRICATION: Part = Part::Service(Service::Fabrication);
const LIFE_SUPPORT: Part = Part::Service(Service::LifeSupport);
const LOOK_SECONDS: u64 = 10;

/// Ten-second looks by a player who is watching. Each has the upgrades that were sensible, whether
/// one was affordable, and the rate at its end.
fn looks(looks: &[(&[Part], bool, f64)]) -> Vec<Look> {
    looks
        .iter()
        .zip(0..)
        .map(|(&(sensible, can_afford_one, rate), index)| Look {
            at: Duration::from_secs(index * LOOK_SECONDS),
            lasts: Duration::from_secs(LOOK_SECONDS),
            is_watching: true,
            presses: Presses::default(),
            bought: [0; 4],
            started_stage: false,
            choice: Some(Choice {
                sensible: sensible.iter().copied().map(Purchase::Upgrade).collect(),
                can_afford_one,
                bottleneck: *sensible.first().unwrap_or(&FABRICATION),
            }),
            rate,
            made: 0.0,
            levels: [1; 4],
            crew: 2,
            reached: Vec::new(),
        })
        .collect()
}

fn value(looks: &[Look], name: &str) -> Value {
    let measures = measures(looks);
    let found = measures.iter().find(|measure| measure.name == name);
    found.unwrap_or_else(|| panic!("no {name}")).value.clone()
}

const CHOICE: &str = "Time with two or more sensible purchases";
const ONLY_CHOICE: &str = "Time with only one sensible purchase";
const WAIT: &str = "Longest wait with nothing sensible affordable";
const MOVES: &str = "Bottleneck moves";
const SLOWEST_DOUBLING: &str = "Slowest doubling";
const STALL: &str = "Longest stall in Materials/s";

#[test]
fn time_is_split_by_how_many_purchases_are_sensible() {
    let looks = looks(&[
        (&[FABRICATION], false, 1.0),
        (&[FABRICATION], false, 1.0),
        (&[LIFE_SUPPORT], false, 1.0),
        (&[LIFE_SUPPORT, FABRICATION], false, 1.0),
    ]);

    assert_eq!(value(&looks, CHOICE), Value::Share(0.25));
    assert_eq!(
        value(&looks, ONLY_CHOICE),
        Value::Text("75% (Fabrication 50%)".to_owned())
    );
}

#[test]
fn time_away_counts_neither_as_a_choice_nor_as_a_wait() {
    let mut looks = looks(&[
        (&[LIFE_SUPPORT, FABRICATION], false, 1.0),
        (&[FABRICATION], false, 1.0),
        (&[FABRICATION], false, 1.0),
    ]);
    for look in &mut looks[1..] {
        look.is_watching = false;
    }

    assert_eq!(value(&looks, CHOICE), Value::Share(1.0));
    assert_eq!(value(&looks, WAIT), Value::Seconds(10));
}

#[test]
fn a_wait_ends_when_something_is_affordable_or_bought() {
    let mut looks = looks(&[
        (&[FABRICATION], false, 1.0),
        (&[FABRICATION], true, 1.0),
        (&[FABRICATION], false, 1.0),
        (&[FABRICATION], false, 1.0),
        (&[FABRICATION], false, 1.0),
    ]);
    assert_eq!(value(&looks, WAIT), Value::Seconds(30));

    looks[4].bought[3] = 1;

    assert_eq!(value(&looks, WAIT), Value::Seconds(20));

    looks[3].started_stage = true;

    assert_eq!(value(&looks, WAIT), Value::Seconds(10));
}

#[test]
fn the_bottleneck_moves_when_another_part_has_to_grow_next() {
    let looks = looks(&[
        (&[FABRICATION], false, 1.0),
        (&[LIFE_SUPPORT], false, 1.0),
        (&[LIFE_SUPPORT], false, 1.0),
        (&[FABRICATION], false, 1.0),
    ]);

    assert_eq!(value(&looks, MOVES), Value::Count(2));
}

#[test]
fn growth_that_has_stopped_is_measured_up_to_the_end() {
    let none: &[Part] = &[];
    let growing = looks(&[
        (none, false, 1.0),
        (none, false, 1.5),
        (none, false, 1.5),
        (none, false, 2.0),
    ]);
    assert_eq!(value(&growing, SLOWEST_DOUBLING), Value::Seconds(30));
    assert_eq!(value(&growing, STALL), Value::Seconds(20));

    // The rate dips and only returns to where it was, which isn't growth.
    let stopped = looks(&[
        (none, false, 1.0),
        (none, false, 0.5),
        (none, false, 1.0),
        (none, false, 1.0),
    ]);
    assert_eq!(value(&stopped, SLOWEST_DOUBLING), Value::AtLeastSeconds(30));
    assert_eq!(value(&stopped, STALL), Value::AtLeastSeconds(30));
}
