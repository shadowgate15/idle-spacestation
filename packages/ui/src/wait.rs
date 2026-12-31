//! How the game waits before it next catches up with the clock. Timers differ by platform, so each
//! platform crate supplies one.

use std::{future::Future, pin::Pin, rc::Rc, time::Duration};

use dioxus::prelude::*;

type Wait = Rc<dyn Fn(Duration) -> Pin<Box<dyn Future<Output = ()>>>>;

/// Gives the game its way to wait. Call it in a component above `GameScreen`. A wait may end late,
/// such as in a browser's background tab, because the session measures how long it really was.
pub fn use_wait_provider<F: Future<Output = ()> + 'static>(wait: impl Fn(Duration) -> F + 'static) {
    use_context_provider(|| -> Wait { Rc::new(move |duration| Box::pin(wait(duration))) });
}

pub(crate) fn use_wait() -> Wait {
    use_context()
}
