//! How the game learns how much time has passed. Timers differ by platform, so each platform
//! crate supplies a [`Clock`].

use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use dioxus::prelude::*;
use web_time::{Instant, SystemTime};

/// Each platform's way of measuring how much time has passed. It may be asked from
/// any thread.
pub trait Clock: Send + Sync {
    /// The time that has passed since this was last called, even if the computer was asleep.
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

/// What the session needs to know of the time, from the platform's clock and the calendar.
pub(crate) struct SessionClock(pub Arc<dyn Clock>);

impl session::Clock for SessionClock {
    fn take_elapsed(&self) -> Duration {
        self.0.take_elapsed()
    }

    fn calendar(&self) -> Duration {
        calendar_time()
    }
}

/// Measures the time between laps, for building a [`Clock`]. Timers can fire late, so time is
/// always measured and never counted in ticks.
pub struct Stopwatch(Mutex<Moment>);

/// A moment by a timer, which is steady, and by the calendar, which goes on while the computer is
/// asleep.
struct Moment {
    timer: Instant,
    calendar: Duration,
}

impl Moment {
    fn now() -> Self {
        Self {
            timer: Instant::now(),
            calendar: calendar_time(),
        }
    }
}

impl Stopwatch {
    pub fn start() -> Self {
        Self(Mutex::new(Moment::now()))
    }

    /// The time since the last lap, or since the start.
    pub fn lap(&self) -> Duration {
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let now = Moment::now();
        let passed = game::time_passed(
            now.timer.saturating_duration_since(last.timer),
            now.calendar.saturating_sub(last.calendar),
        );
        *last = now;
        passed
    }
}

/// The time now by the computer's clock, as the time since the start of 1970. It can be compared
/// between sessions, unlike a timer, but the player can change it.
pub(crate) fn calendar_time() -> Duration {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
}
