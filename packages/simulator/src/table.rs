//! Reports as Markdown, to be read or pasted into a pull request.

use std::fmt::Write;

use crate::{
    measures::Value,
    report::{PlayerReport, Report},
};

/// One version of the game.
pub fn summary(report: &Report) -> String {
    tables(report, report, |value, _| value)
}

/// Two versions of the game side by side. Only what changed shows both values.
pub fn comparison(before: &Report, after: &Report) -> String {
    let both = |after: String, before: String| {
        if before == after {
            after
        } else {
            format!("{before} → **{after}**")
        }
    };
    tables(after, before, both)
}

fn tables(report: &Report, other: &Report, cell: impl Fn(String, String) -> String) -> String {
    let mut text = String::new();
    let mut line = |line: String| writeln!(text, "{line}").expect("text can always grow");
    for (player, other) in report.players.iter().zip(&other.players) {
        line(format!("### {}\n", player.name));
        let stages: Vec<&str> = player.stages.iter().map(|stage| &*stage.name).collect();
        line(format!("| | {} |", stages.join(" | ")));
        line(format!("|---|{}", "---|".repeat(stages.len())));
        for row in 0..player.stages[0].measures.len() {
            let cells: Vec<String> = player
                .stages
                .iter()
                .zip(&other.stages)
                .map(|(stage, other)| {
                    cell(
                        show(&stage.measures[row].value),
                        show(&other.measures[row].value),
                    )
                })
                .collect();
            line(format!(
                "| {} | {} |",
                player.stages[0].measures[row].name,
                cells.join(" | ")
            ));
        }
        line(String::new());
    }

    let players: Vec<(&PlayerReport, &PlayerReport)> = report
        .players
        .iter()
        .zip(&other.players)
        .filter(|(player, _)| !player.milestones.is_empty())
        .collect();
    line("### Milestones\n".to_owned());
    let names: Vec<&str> = players.iter().map(|(player, _)| &*player.name).collect();
    line(format!("| | {} |", names.join(" | ")));
    line(format!("|---|{}", "---|".repeat(names.len())));
    for (row, (name, _)) in players[0].0.milestones.iter().enumerate() {
        let show = |player: &PlayerReport| {
            player.milestones[row]
                .1
                .map_or("not reached".to_owned(), duration)
        };
        let cells: Vec<String> = players
            .iter()
            .map(|(player, other)| cell(show(player), show(other)))
            .collect();
        line(format!("| {name} | {} |", cells.join(" | ")));
    }
    text
}

fn show(value: &Value) -> String {
    match value {
        Value::Share(share) => format!("{:.0}%", share * 100.0),
        Value::Seconds(seconds) => duration(*seconds),
        Value::AtLeastSeconds(seconds) => format!("over {}", duration(*seconds)),
        Value::Count(count) => count.to_string(),
        Value::Amount(amount) => short(*amount),
        Value::Text(text) => text.clone(),
        Value::Nothing => "–".to_owned(),
    }
}

/// The two largest units, such as "2 h 5 min".
pub(crate) fn duration(seconds: u64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3_600, seconds / 86_400);
    let pair = |large: u64, unit: &str, small: u64, small_unit: &str| {
        if small == 0 {
            format!("{large} {unit}")
        } else {
            format!("{large} {unit} {small} {small_unit}")
        }
    };
    if days > 0 {
        pair(days, "d", hours % 24, "h")
    } else if hours > 0 {
        pair(hours, "h", minutes % 60, "min")
    } else if minutes > 0 {
        pair(minutes, "min", seconds % 60, "s")
    } else {
        format!("{seconds} s")
    }
}

fn short(amount: f64) -> String {
    for (size, suffix) in [(1e9, "B"), (1e6, "M"), (1e3, "k")] {
        if amount >= size {
            return format!("{:.1}{suffix}", amount / size);
        }
    }
    format!("{amount:.1}")
}
