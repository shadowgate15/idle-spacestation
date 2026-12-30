use std::{future::Future, pin::Pin, time::Duration};

use ui::{Clock, Stopwatch};

/// Browsers slow a background tab's timers, but the game still wakes to measure the time.
pub struct WebClock(Stopwatch);

impl WebClock {
    pub fn start() -> Self {
        Self(Stopwatch::start())
    }
}

impl Clock for WebClock {
    fn take_elapsed(&self) -> Duration {
        self.0.lap()
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(gloo_timers::future::sleep(duration))
    }
}
