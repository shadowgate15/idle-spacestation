//! Checking the simulated players against a person, from the save their playtest left.

use std::fmt::Write;

use game::{LoadError, Station};

use crate::{
    game_play::{play, Look},
    measures::part_name,
    player::{Eager, Planner, Player},
    prospects::{levels, Levels, Prospects, PARTS},
    report::PERIODS,
    table::duration,
};

type NewPlayer = fn() -> Box<dyn Player>;

/// The saved station beside each simulated player's when they had bought as many upgrades. A save
/// doesn't say how long it was played for.
pub fn match_save(text: &str) -> Result<String, LoadError> {
    let saved = Station::load(text)?;
    let bought = total(levels(&saved));
    let mut columns = vec![(
        "Playtest".to_owned(),
        levels(&saved),
        saved.view().crew.headcount,
    )];
    let players: [(&str, NewPlayer); 2] = [
        ("Planner", || Box::new(Planner::default())),
        ("Eager", || Box::new(Eager::default())),
    ];
    for (name, new_player) in players {
        let looks = looks_until(new_player, bought);
        let caught_up = looks.iter().find(|look| total(look.levels) >= bought);
        let look = caught_up.or(looks.last()).expect("a game has looks");
        let behind = if caught_up.is_some() {
            ""
        } else {
            " (fewer upgrades)"
        };
        columns.push((
            format!("{name}, after {}{behind}", duration(look.at.as_secs())),
            look.levels,
            look.crew,
        ));
    }

    let mut table = String::new();
    let mut row = |name: &str, cells: Vec<String>| {
        writeln!(table, "| {name} | {} |", cells.join(" | ")).expect("text can always grow");
    };
    row("", columns.iter().map(|column| column.0.clone()).collect());
    row("---", vec!["---".to_owned(); columns.len()]);
    for (index, part) in PARTS.into_iter().enumerate() {
        let levels = columns.iter().map(|column| column.1[index].to_string());
        row(&format!("{} level", part_name(part)), levels.collect());
    }
    let crew = columns.iter().map(|column| column.2.to_string());
    row("Crew", crew.collect());
    Ok(table)
}

/// A game that lasts until this many upgrades have been bought, or for the longest period.
fn looks_until(new_player: NewPlayer, bought: u64) -> Vec<Look> {
    let mut looks = Vec::new();
    // Most playtests are short, so a long game is only played when a shorter one wasn't enough.
    for (_, length) in PERIODS {
        looks = play(
            &mut Station::new("Long Patience"),
            &mut *new_player(),
            &mut Prospects::default(),
            length,
            false,
        );
        if looks.iter().any(|look| total(look.levels) >= bought) {
            break;
        }
    }
    looks
}

fn total(levels: Levels) -> u64 {
    levels.iter().sum()
}
