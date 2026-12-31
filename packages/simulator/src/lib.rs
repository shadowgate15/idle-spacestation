//! Plays the game with simulated players, and measures how each game went.
//!
//! A [`Player`] acts on a station through the game's public interface, [`play`] records what every
//! look at the screen found, and [`measure`] turns those looks into a [`Report`]. The same version
//! of the game always gives the same report.

mod game_play;
mod measures;
mod player;
mod prospects;
mod report;
mod save_match;
mod table;

pub use game_play::{play, Choice, Look, Milestone, Upgrades};
pub use measures::{measures, Measure, Value};
pub use player::{Careless, CheckIn, Eager, Planner, Player, Presses};
pub use prospects::{Prospects, Purchase, PARTS};
pub use report::{measure, PeriodReport, PlayerReport, Report, PERIODS};
pub use save_match::match_save;
pub use table::{comparison, summary};
