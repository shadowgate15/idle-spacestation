//! How quantities from `game` are written on screen.

use std::time::Duration;

use game::{Resource, ResourceAmount};

const POWER_UNITS: [&str; 10] = ["kW", "MW", "GW", "TW", "PW", "EW", "ZW", "YW", "RW", "QW"];
const AMOUNT_UNITS: [&str; 5] = ["", "k", "M", "B", "T"];

/// Amounts below this are written in full.
const ABBREVIATE_FROM: f64 = 10_000.0;

/// Power, given in kW.
pub fn power(kilowatts: f64) -> String {
    let (figure, unit) = scaled(kilowatts, &POWER_UNITS, f64::round);
    format!("{figure} {unit}")
}

/// Power generated and wanted, and the gap between them.
pub struct PowerComparison {
    pub generated: String,
    pub wanted: String,
    pub gap: String,
}

/// Compares power, given in kW. The gap is between the figures as they are shown, so the three
/// always agree. A shortage never reads as nothing: what is wanted is raised to the next figure.
pub fn compare_power(generated: f64, wanted: f64) -> PowerComparison {
    const JUST_ABOVE: f64 = 1.0 + 1e-6;

    let generated_shown = shown(generated, &POWER_UNITS, f64::round);
    let mut wanted_shown = shown(wanted, &POWER_UNITS, f64::round);
    if wanted > generated && wanted_shown <= generated_shown {
        wanted_shown = shown(generated_shown * JUST_ABOVE, &POWER_UNITS, f64::ceil);
    }
    PowerComparison {
        generated: power(generated_shown),
        wanted: power(wanted_shown),
        gap: power((wanted_shown - generated_shown).abs()),
    }
}

/// A whole amount, rounded down so it never shows more than there is.
pub fn amount(value: f64) -> String {
    whole(value, f64::floor)
}

/// A whole amount still to be found, rounded up so it never shows less than it takes.
pub fn amount_needed(value: f64) -> String {
    whole(value, f64::ceil)
}

/// What something costs. Amounts are rounded up, so that nothing looks closer than it is.
pub fn cost(amounts: &[ResourceAmount]) -> String {
    amounts
        .iter()
        .map(|amount| match amount.resource {
            Resource::Materials => format!("{} Materials", amount_needed(amount.amount)),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Whether a cost can be paid, given what the station still lacks of it.
pub fn affordability(missing: &[ResourceAmount]) -> String {
    if missing.is_empty() {
        "Affordable".to_string()
    } else {
        format!("{} short", cost(missing))
    }
}

/// A number of people.
pub fn headcount(people: u64) -> String {
    amount(people as f64)
}

pub fn rate(per_second: f64) -> String {
    if per_second < 100.0 {
        format!("{per_second:.2} / s")
    } else {
        let (figure, unit) = scaled(per_second, &AMOUNT_UNITS, f64::round);
        format!("{figure}{unit} / s")
    }
}

/// Time still to wait, rounded up so it never reads as nothing.
pub fn countdown(time: Duration) -> String {
    format!("{:.0} s", time.as_secs_f64().ceil())
}

/// A long time, in its two largest units, rounded down.
pub fn time_away(time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    let (days, hours, minutes) = (minutes / (24 * 60), minutes / 60 % 24, minutes % 60);
    let day_word = if days == 1 { "day" } else { "days" };
    match (days, hours, minutes) {
        (0, 0, _) => format!("{minutes} min"),
        (0, _, 0) => format!("{hours} h"),
        (0, _, _) => format!("{hours} h {minutes} min"),
        (_, 0, _) => format!("{days} {day_word}"),
        _ => format!("{days} {day_word} {hours} h"),
    }
}

/// A long time still to wait, rounded up to whole minutes so it never reads as nothing.
pub fn time_left(time: Duration) -> String {
    let minutes = time.as_nanos().div_ceil(60_000_000_000).max(1);
    time_away(Duration::from_secs(minutes as u64 * 60))
}

/// A fraction as a percentage. Only a complete fraction reads as 100%.
pub fn percent(fraction: f64) -> String {
    let rounded = (fraction * 100.0).round();
    let shown = if fraction < 1.0 {
        rounded.min(99.0)
    } else {
        rounded
    };
    format!("{shown:.0}%")
}

/// How much of a task is done, as a percentage rounded down so that it never looks nearer to the end
/// than it is.
pub fn percent_done(fraction: f64) -> String {
    format!("{:.0}%", (fraction * 100.0).floor())
}

fn whole(value: f64, round: fn(f64) -> f64) -> String {
    let rounded = round(value);
    if rounded < ABBREVIATE_FROM {
        return format!("{rounded:.0}");
    }
    let (figure, unit) = scaled(value, &AMOUNT_UNITS, round);
    format!("{figure}{unit}")
}

/// A figure below 1000 and its unit, each unit being a thousand of the one before. Past the last
/// unit the figure is written as a power of ten.
fn scaled(value: f64, units: &[&'static str], round: fn(f64) -> f64) -> (String, &'static str) {
    if let Some((figure, _, unit)) = in_units(value, units, round) {
        return (figure.to_string(), unit);
    }
    let largest = 1_000_f64.powi(units.len() as i32 - 1);
    (
        format!("{:.2e}", value / largest),
        units.last().copied().unwrap_or_default(),
    )
}

/// The value that `scaled` writes.
fn shown(value: f64, units: &[&'static str], round: fn(f64) -> f64) -> f64 {
    in_units(value, units, round).map_or(value, |(figure, size, _)| figure * size)
}

/// A figure below 1000, the size of its unit and the unit, or `None` past the last unit.
fn in_units(
    value: f64,
    units: &[&'static str],
    round: fn(f64) -> f64,
) -> Option<(f64, f64, &'static str)> {
    let mut size = 1.0;
    for unit in units {
        // Rounding comes first, so 999.96 becomes 1 of the next unit rather than 1000 of this one.
        let figure = to_figure(value, size, round);
        if figure < 1_000.0 {
            return Some((figure, size, unit));
        }
        size *= 1_000.0;
    }
    None
}

/// How many of a unit of `size` a value is, to one decimal place, or whole from 100.
fn to_figure(value: f64, size: f64, round: fn(f64) -> f64) -> f64 {
    // Dividing by a tenth of the unit, rather than multiplying a fraction by ten, keeps exact
    // figures exact when rounding up or down.
    let tenths = round(value / (size / 10.0)) / 10.0;
    if tenths < 100.0 {
        tenths
    } else {
        round(value / size)
    }
}
