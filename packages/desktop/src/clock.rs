use std::{
    future::Future,
    mem,
    pin::Pin,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use ui::{Clock, Stopwatch};

const MEASURE_EVERY: Duration = Duration::from_millis(250);

/// Measures time on a tokio task instead of in the game's own loop. Dioxus stops running every
/// future while it waits for a hidden window to acknowledge an edit, which can take minutes.
/// The time collected here is still whole when the game catches up, and each gap is short enough
/// to tell a stalled window from a sleeping computer.
pub struct DesktopClock {
    elapsed: Arc<Mutex<Duration>>,
}

impl DesktopClock {
    /// Must be called within a tokio runtime, which Dioxus provides to every component.
    pub fn start() -> Self {
        let elapsed = Arc::new(Mutex::new(Duration::ZERO));
        tokio::spawn({
            let elapsed = elapsed.clone();
            async move {
                let stopwatch = Stopwatch::start();
                loop {
                    tokio::time::sleep(MEASURE_EVERY).await;
                    let gap = stopwatch.lap();
                    *elapsed.lock().unwrap_or_else(PoisonError::into_inner) += gap;
                }
            }
        });
        Self { elapsed }
    }
}

impl Clock for DesktopClock {
    fn take_elapsed(&self) -> Duration {
        mem::take(&mut *self.elapsed.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(tokio::time::sleep(duration))
    }
}
