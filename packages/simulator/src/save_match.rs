//! Checking the simulated players against a person, from the save their playtest left.

use std::{fmt::Write, time::Duration};

use game::{LoadError, Station};

use crate::{
    game_play::play,
    measures::part_name,
    player::{Eager, Planner, Player},
    prospects::{levels, Levels, Prospects, PARTS},
    report::STAGES,
    table::duration,
};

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
    let players: [(&str, &mut dyn Player); 2] = [
        ("Planner", &mut Planner::default()),
        ("Eager", &mut Eager::default()),
    ];
    for (name, player) in players {
        let mut station = Station::new("Long Patience");
        let longest: Duration = STAGES[1].1;
        let looks = play(
            &mut station,
            player,
            &mut Prospects::default(),
            longest,
            false,
        );
        let look = looks
            .iter()
            .find(|look| total(look.levels) >= bought)
            .or(looks.last())
            .expect("a game has looks");
        columns.push((
            format!("{name}, after {}", duration(look.at.as_secs())),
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

fn total(levels: Levels) -> u64 {
    levels.iter().sum()
}
