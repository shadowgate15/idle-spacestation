//! This crate contains all shared UI for the workspace.

mod absence;
mod action_button;
mod appearance;
mod automation;
mod clock;
mod crew_control;
#[cfg(debug_assertions)]
mod development_tools;
mod dialog;
mod focus;
mod format;
mod game_state;
mod headline;
mod launch;
mod live_station;
mod notice;
mod panels;
mod power_control;
mod saving;
mod screen;
mod service_block;
mod settings;
mod shape;
mod sound;
mod stage;
mod status_line;
mod strip;
mod too_narrow;
mod upgrade_button;

pub use clock::{use_clock_provider, Clock, Stopwatch};
pub use saving::{use_storage_provider, Storage, StorageError, StorageKey};
pub use screen::GameScreen;
pub use sound::use_out_of_sight_provider;
