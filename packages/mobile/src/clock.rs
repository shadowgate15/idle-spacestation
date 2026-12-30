use std::{future::Future, pin::Pin, time::Duration};

use ui::{Clock, Stopwatch};

pub struct MobileClock(Stopwatch);

impl MobileClock {
    pub fn start() -> Self {
        Self(Stopwatch::start())
    }
}

impl Clock for MobileClock {
    fn take_elapsed(&self) -> Duration {
        self.0.lap()
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(tokio::time::sleep(duration))
    }
}
