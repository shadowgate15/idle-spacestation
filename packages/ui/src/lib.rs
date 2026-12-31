//! This crate contains all shared UI for the workspace.

mod absence;
mod action_button;
mod appearance;
mod automation;
mod clock;
mod construction_block;
mod crew_control;
mod dialog;
#[cfg(debug_assertions)]
mod fast_forward;
mod focus;
mod format;
mod game_state;
mod headline;
mod launch;
mod notice;
mod panels;
mod power_control;
mod screen;
mod service_block;
mod settings;
mod shape;
mod sound;
mod stage;
mod status_line;
mod storage;
mod strip;
mod too_narrow;
mod upgrade_button;

pub use clock::{use_clock_provider, Clock, Stopwatch};
pub use screen::GameScreen;
pub use sound::use_out_of_sight_provider;
pub use storage::use_storage_provider;
