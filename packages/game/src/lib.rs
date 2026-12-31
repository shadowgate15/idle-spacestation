//! The station's state and every rule of the game.
//!
//! Create a [`Station`], [`apply`](Station::apply) the player's [`Action`]s to it,
//! [`advance`](Station::advance) it by the time that has passed and read its [`View`].
//! [`save`](Station::save) turns it into text and [`load`](Station::load) turns that back. This
//! crate never reads the clock, storage or a source of randomness: whatever it needs from
//! outside is passed in.

mod absence;
mod action;
mod automation;
mod balance;
mod construction;
mod cooling;
mod crew;
mod efficiency;
mod follow_up;
mod headline;
mod launch;
mod log;
mod materials;
mod name;
mod power;
mod reactor;
mod save;
mod service;
mod shortage;
mod station;
mod time;
mod tuning;
mod upgrade;
mod view;

pub use absence::Absence;
pub use action::{Action, Refusal};
pub use automation::AutomationView;
pub use balance::BalanceView;
pub use construction::{ConstructionView, Stage, StageCondition, StageView};
pub use cooling::ReactorCooling;
pub use crew::CrewView;
pub use efficiency::{Cause, Status};
pub use launch::Launch;
pub use log::Event;
pub use materials::{MaterialsView, Resource, ResourceAmount};
pub use name::{another_name, suggested_name};
pub use power::{PowerLimit, PowerView};
pub use reactor::ReactorView;
pub use save::{saved_at, LoadError};
pub use service::{Operation, Service, ServiceCondition, ServiceView};
pub use shortage::Shortage;
pub use station::Station;
pub use time::time_passed;
pub use upgrade::{AddedNeeds, Gain, Part, UpgradeView};
pub use view::View;
