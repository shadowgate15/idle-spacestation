use std::time::Duration;

/// How a session learns the time. It may be asked from any thread.
pub trait Clock: Send + Sync {
    /// The time that has passed since this was last called, even if the computer was asleep.
    fn take_elapsed(&self) -> Duration;

    /// The time now by the computer's clock, as the time since the start of 1970. It can be
    /// compared between sessions, unlike a timer, but the player can change it.
    fn calendar(&self) -> Duration;
}
