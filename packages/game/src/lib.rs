//! The station's state and every rule of the game.
//!
//! Create a [`Station`], [`apply`](Station::apply) the player's [`Action`]s to it,
//! [`advance`](Station::advance) it by the time that has passed and read its [`View`]. This
//! crate never reads the clock, storage or a source of randomness: whatever it needs from
//! outside is passed in.

mod action;
mod cooling;
mod crew;
mod efficiency;
mod materials;
mod power;
mod reactor;
mod service;
mod station;
mod time;
mod tuning;
mod upgrade;
mod view;

pub use action::{Action, Refusal};
pub use cooling::ReactorCooling;
pub use crew::CrewView;
pub use efficiency::{Cause, Status};
pub use materials::{MaterialsView, Resource, ResourceAmount};
pub use power::PowerView;
pub use reactor::ReactorView;
pub use service::{Operation, Service, ServiceCondition, ServiceView};
pub use station::Station;
pub use upgrade::{AddedNeeds, Gain, Part, UpgradeView};
pub use view::View;
