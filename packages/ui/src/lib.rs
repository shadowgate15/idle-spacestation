//! This crate contains all shared UI for the workspace.

mod absence;
mod action_button;
mod appearance;
mod automation;
mod construction_block;
mod copied_station;
mod crew_control;
#[cfg(debug_assertions)]
mod development_tools;
mod dialog;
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
mod update_needed;
mod upgrade_button;
mod wait;

pub use game_state::{use_kept_session_provider, KeptSession};
pub use screen::GameScreen;
pub use sound::use_out_of_sight_provider;
pub use storage::use_storage_provider;
pub use wait::use_wait_provider;
