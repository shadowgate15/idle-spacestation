//! How the game learns how much time has passed. Timers differ by platform, so each platform
//! crate supplies a [`Clock`].

use std::{cell::Cell, future::Future, pin::Pin, rc::Rc, time::Duration};

use dioxus::prelude::*;
use web_time::Instant;

/// Each platform's way of measuring how long the station has been running.
pub trait Clock {
    /// The time the station has been running since this was last called.
    fn take_elapsed(&self) -> Duration;

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>>;
}

/// Gives the game its clock. Call it in a component above `GameScreen`.
pub fn use_clock_provider<C: Clock + 'static>(clock: impl FnOnce() -> C) {
    use_context_provider(|| Rc::new(clock()) as Rc<dyn Clock>);
}

pub(crate) fn use_clock() -> Rc<dyn Clock> {
    use_context()
}

/// Measures the time between laps, for building a [`Clock`]. Timers can fire late, so time is
/// always measured and never counted in ticks.
pub struct Stopwatch(Cell<Instant>);

impl Stopwatch {
    pub fn start() -> Self {
        Self(Cell::new(Instant::now()))
    }

    /// The time since the last lap, or since the start. It is zero if the computer was asleep.
    pub fn lap(&self) -> Duration {
        let now = Instant::now();
        game::time_awake(now.saturating_duration_since(self.0.replace(now)))
    }
}
