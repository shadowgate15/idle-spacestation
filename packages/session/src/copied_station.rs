//! The text that takes a station from one device to another.
//!
//! It is a save, compressed and written between brackets in characters that no message or email
//! changes: `[Idle Spacestation eNpVj…]`. Compressing it also adds a checksum, so a letter lost on
//! the way can't turn it into a slightly different station.
//!
//! Every later version has to read it, just as it does a save.

use std::{error::Error, fmt, time::Duration};

use base64::{engine::general_purpose::STANDARD_NO_PAD, Engine};
use game::{LoadError, Station, View};
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_to_vec_zlib_with_limit};

use crate::clock::Moment;

const START: &str = "[Idle Spacestation ";
const END: char = ']';

const BEST_COMPRESSION: u8 = 9;

/// Far more than any save, so that a text made to grow without end can't use up the memory.
const LONGEST_SAVE: usize = 1024 * 1024;

/// A station that the player has copied, perhaps on another device, and may put in this one's place.
#[derive(Clone, Debug, PartialEq)]
pub struct CopiedStation {
    pub(crate) station: Station,
    /// The time since the start of 1970.
    pub(crate) copied_at: Duration,
    copied_for: Duration,
}

impl CopiedStation {
    /// What there is to know about it, as it was when it was copied.
    pub fn view(&self) -> View {
        self.station.view()
    }

    /// How long ago it was copied, when the text was read.
    pub fn copied_for(&self) -> Duration {
        self.copied_for
    }
}

/// Why a text can't be used as a station. Displays as the station telling the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopiedStationError {
    /// There is no copied station in it.
    NotAStation,
    /// Some of it was lost or changed on the way, or it describes a station that can't exist.
    Damaged,
    /// It is from a later version of the game than this.
    Newer,
}

impl fmt::Display for CopiedStationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CopiedStationError::NotAStation => {
                "I can't find a station in that. Nothing has changed."
            }
            CopiedStationError::Damaged => {
                "Part of that station is missing or damaged. Nothing has changed. Try copying it again."
            }
            CopiedStationError::Newer => {
                "That station is from a newer version of me. Nothing has changed. Update me, then paste it again."
            }
        })
    }
}

impl Error for CopiedStationError {}

/// The text for a save.
pub fn write(save: &str) -> String {
    let compressed = compress_to_vec_zlib(save.as_bytes(), BEST_COMPRESSION);
    format!("{START}{}{END}", STANDARD_NO_PAD.encode(compressed))
}

/// The first copied station in a text that can be used, or what is wrong with the last. There may
/// be several, such as when the player pastes again after one that was cut short.
pub fn read(text: &str, now: Moment) -> Result<CopiedStation, CopiedStationError> {
    // Emails break long lines, and quote them with marks at the start of each.
    let text = without_marks(text);
    let start = without_marks(START);
    let mut problem = CopiedStationError::NotAStation;
    for rest in text.split(&start).skip(1) {
        match read_after_start(rest, now) {
            Ok(copied) => return Ok(copied),
            Err(error) => problem = error,
        }
    }
    Err(problem)
}

fn read_after_start(text: &str, now: Moment) -> Result<CopiedStation, CopiedStationError> {
    let (encoded, _) = text.split_once(END).ok_or(CopiedStationError::Damaged)?;
    let save = decode(encoded).ok_or(CopiedStationError::Damaged)?;
    let station = Station::load(&save).map_err(|error| match error {
        LoadError::Newer => CopiedStationError::Newer,
        // No version that can copy a station is too early for this one to read.
        LoadError::Unreadable | LoadError::Incompatible => CopiedStationError::Damaged,
    })?;
    let copied_at = game::saved_at(&save).ok_or(CopiedStationError::Damaged)?;
    Ok(CopiedStation {
        station,
        copied_at,
        copied_for: now.calendar.saturating_sub(copied_at),
    })
}

/// Only the characters that a copied station is made of.
fn without_marks(text: &str) -> String {
    text.chars()
        .filter(|character| character.is_ascii_alphanumeric() || "+/[]".contains(*character))
        .collect()
}

fn decode(encoded: &str) -> Option<String> {
    let compressed = STANDARD_NO_PAD.decode(encoded).ok()?;
    let save = decompress_to_vec_zlib_with_limit(&compressed, LONGEST_SAVE).ok()?;
    String::from_utf8(save).ok()
}
