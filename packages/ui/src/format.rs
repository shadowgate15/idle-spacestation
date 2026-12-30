//! How quantities from `game` are written on screen.

/// Power, from kW.
pub fn power(kilowatts: f64) -> String {
    format!("{} kW", (kilowatts * 10.0).round() / 10.0)
}

/// A whole amount, rounded down so it never shows more than there is.
pub fn amount(value: f64) -> String {
    format!("{:.0}", value.floor())
}

pub fn rate(per_second: f64) -> String {
    format!("+{per_second:.2} / s")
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
