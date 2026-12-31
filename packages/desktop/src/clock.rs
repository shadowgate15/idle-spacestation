use std::{future::Future, pin::Pin, time::Duration};

use ui::{Clock, Stopwatch};

/// Dioxus can stop running the game's own loop for minutes while the window is hidden. The time is
/// then still measured by whichever thread saves the game.
pub struct DesktopClock(Stopwatch);

impl DesktopClock {
    pub fn start() -> Self {
        Self(Stopwatch::start())
    }
}

impl Clock for DesktopClock {
    fn take_elapsed(&self) -> Duration {
        self.0.lap()
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(tokio::time::sleep(duration))
    }
}
