//! What the station is called.

use crate::{action::Refusal, station::Station, tuning};

/// Names in the station's own dry style, for a station the player hasn't named yet.
const SUGGESTED_NAMES: [&str; 24] = [
    "Long Patience",
    "Adequate Shielding",
    "Mostly Airtight",
    "Provisional Arrangement",
    "Nominal Until Noted",
    "Within Tolerance",
    "Reasonable Doubt",
    "Some Assembly Required",
    "Quiet Competence",
    "Acceptable Draught",
    "Pending Review",
    "Further Notice",
    "Best Available Option",
    "Load-Bearing Optimism",
    "Modest Expectations",
    "No Cause for Alarm",
    "Sufficient Lighting",
    "Technically Habitable",
    "Measured Response",
    "Standing Room Only",
    "Unremarkable Orbit",
    "Previously Unoccupied",
    "Minor Rattle",
    "Second Opinion",
];

/// A name for a new station. Any `choice` works, and the next one along gives another name. The
/// caller picks it, since this crate has no source of randomness.
pub fn suggested_name(choice: u64) -> &'static str {
    SUGGESTED_NAMES[(choice % SUGGESTED_NAMES.len() as u64) as usize]
}

/// The same, but never `name` itself, so that a station doesn't suggest its own name for another.
pub fn another_name(choice: u64, name: &str) -> &'static str {
    let suggested = suggested_name(choice);
    if suggested == name {
        suggested_name(choice % SUGGESTED_NAMES.len() as u64 + 1)
    } else {
        suggested
    }
}

impl Station {
    pub(crate) fn rename(&mut self, name: &str) -> Result<(), Refusal> {
        self.name = accepted(name)?.to_string();
        Ok(())
    }
}

/// The name a station gets when the player enters `name`, unless it breaks a rule.
pub(crate) fn accepted(name: &str) -> Result<&str, Refusal> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::NameBlank);
    }
    if name.chars().count() > tuning::LONGEST_NAME {
        return Err(Refusal::NameTooLong);
    }
    Ok(name)
}
