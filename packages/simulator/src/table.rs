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

/// Players, measures and milestones are matched by name, since a report from an earlier version of
/// the simulator can lack some.
fn tables(report: &Report, other: &Report, cell: impl Fn(String, String) -> String) -> String {
    let mut text = String::new();
    let mut line = |line: String| writeln!(text, "{line}").expect("text can always grow");
    let other_player = |name: &str| other.players.iter().find(|player| player.name == name);
    for player in &report.players {
        line(format!("### {}\n", player.name));
        line(heading(player.periods.iter().map(|period| &*period.name)));
        for (index, measure) in player.periods[0].measures.iter().enumerate() {
            let cells = player.periods.iter().map(|period| {
                let value = other_player(&player.name).and_then(|player| {
                    let period = player.periods.iter().find(|one| one.name == period.name)?;
                    let found = period
                        .measures
                        .iter()
                        .find(|one| one.name == measure.name)?;
                    Some(&found.value)
                });
                cell(
                    show(&period.measures[index].value),
                    show(value.unwrap_or(&Value::Nothing)),
                )
            });
            line(row(&measure.name, cells));
        }
        line(String::new());
    }

    let players = || {
        let has_milestones = |player: &&PlayerReport| !player.milestones.is_empty();
        report.players.iter().filter(has_milestones)
    };
    line("### Milestones\n".to_owned());
    line(heading(players().map(|player| &*player.name)));
    let milestones = players()
        .next()
        .map_or(&[][..], |player| &player.milestones);
    for (name, _) in milestones {
        let reached = |player: &PlayerReport| {
            let &(_, at) = player.milestones.iter().find(|one| one.0 == *name)?;
            Some(at.map_or("not reached".to_owned(), duration))
        };
        let shown = |player: Option<&PlayerReport>| {
            let reached = player.and_then(reached);
            reached.unwrap_or_else(|| show(&Value::Nothing))
        };
        let cells =
            players().map(|player| cell(shown(Some(player)), shown(other_player(&player.name))));
        line(row(name, cells));
    }
    text
}

fn heading<'a>(columns: impl Iterator<Item = &'a str>) -> String {
    let columns: Vec<String> = columns.map(str::to_owned).collect();
    let rule = "---|".repeat(columns.len());
    format!("{}\n|---|{rule}", row("", columns.into_iter()))
}

fn row(name: &str, cells: impl Iterator<Item = String>) -> String {
    format!("| {name} | {} |", cells.collect::<Vec<_>>().join(" | "))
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
