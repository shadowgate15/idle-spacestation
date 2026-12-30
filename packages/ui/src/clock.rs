//! How the game learns how much time has passed. Timers differ by platform, so each platform
//! crate supplies a [`Clock`].

use std::{
    future::Future,
    mem,
    pin::Pin,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use dioxus::prelude::*;
use web_time::Instant;

/// Each platform's way of measuring how long the station has been running. It may be asked from
/// any thread.
pub trait Clock: Send + Sync {
    /// The time the station has been running since this was last called.
    fn take_elapsed(&self) -> Duration;

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>>;
}

/// Gives the game its clock. Call it in a component above `GameScreen`.
pub fn use_clock_provider<C: Clock + 'static>(clock: impl FnOnce() -> C) {
    use_context_provider(|| Arc::new(clock()) as Arc<dyn Clock>);
}

pub(crate) fn use_clock() -> Arc<dyn Clock> {
    use_context()
}

/// Measures the time between laps, for building a [`Clock`]. Timers can fire late, so time is
/// always measured and never counted in ticks.
pub struct Stopwatch(Mutex<Instant>);

impl Stopwatch {
    pub fn start() -> Self {
        Self(Mutex::new(Instant::now()))
    }

    /// The time since the last lap, or since the start. It is zero if the computer was asleep.
    pub fn lap(&self) -> Duration {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Instant::now();
        game::time_awake(now.saturating_duration_since(mem::replace(&mut *last, now)))
    }
}
