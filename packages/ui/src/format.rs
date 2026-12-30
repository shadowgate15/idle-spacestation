//! How quantities from `game` are written on screen.

use std::time::Duration;

const POWER_UNITS: [&str; 10] = ["kW", "MW", "GW", "TW", "PW", "EW", "ZW", "YW", "RW", "QW"];
const AMOUNT_UNITS: [&str; 5] = ["", "k", "M", "B", "T"];

/// Amounts below this are written in full.
const ABBREVIATE_FROM: f64 = 10_000.0;

/// Power, given in kW.
pub fn power(kilowatts: f64) -> String {
    let (figure, unit) = scaled(kilowatts, &POWER_UNITS, f64::round);
    format!("{figure} {unit}")
}

/// Power still to be found, in kW. However small it is, it never reads as nothing.
pub fn power_short(kilowatts: f64) -> String {
    const SMALLEST_SHOWN: f64 = 0.1;
    power(kilowatts.max(SMALLEST_SHOWN))
}

/// A whole amount, rounded down so it never shows more than there is.
pub fn amount(value: f64) -> String {
    whole(value, f64::floor)
}

/// A whole amount still to be found, rounded up so it never shows less than it takes.
pub fn amount_needed(value: f64) -> String {
    whole(value, f64::ceil)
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
    let mut size = 1.0;
    for unit in units {
        // Rounding comes first, so 999.96 becomes 1 of the next unit rather than 1000 of this one.
        let figure = to_figure(value, size, round);
        if figure < 1_000.0 {
            return (figure.to_string(), unit);
        }
        size *= 1_000.0;
    }
    let largest = size / 1_000.0;
    (
        format!("{:.2e}", value / largest),
        units.last().copied().unwrap_or_default(),
    )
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
