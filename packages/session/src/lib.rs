//! One sitting of play: resuming the station, keeping it up to date, saving it and saying what the
//! player should be told about their save.
//!
//! [`open`](Session::open) a [`Session`] with a [`Storage`] and a [`Clock`]. From then on the
//! storage decides when it is saved. This crate knows nothing of Dioxus or of any platform.

mod clock;
mod copied_station;
mod live_station;
mod lock;
mod notice;
mod session;
mod storage;

pub use clock::{Clock, Moment, SystemClock};
pub use copied_station::{CopiedStation, CopiedStationError};
pub use session::{NewerSave, Session};
pub use storage::{Storage, StorageError, StorageKey};
