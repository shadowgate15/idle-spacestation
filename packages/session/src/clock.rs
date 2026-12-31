use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use web_time::{Instant, SystemTime};

use crate::session::lock;

/// Where a session gets all it knows of the time. It may be asked from any thread.
pub trait Clock: Send + Sync {
    fn now(&self) -> Moment;
}

/// A moment by a timer, which is steady, and by the calendar, which goes on while the computer is
/// asleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    /// The time since some moment before the game was opened, or that moment itself. It never goes
    /// back, but may stand still while the computer is asleep.
    pub timer: Duration,
    /// The time since the start of 1970. It can be compared between sessions, unlike a timer, but
    /// the player can change it.
    pub calendar: Duration,
}

/// The computer's own clock.
pub struct SystemClock {
    started: Instant,
}

impl SystemClock {
    pub fn start() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Moment {
        Moment {
            timer: Instant::now().saturating_duration_since(self.started),
            calendar: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default(),
        }
    }
}

/// Measures the time between laps. Whatever wakes the game can do so late, so time is always
/// measured and never counted in ticks.
pub struct Stopwatch {
    clock: Arc<dyn Clock>,
    laps: Mutex<Laps>,
}

struct Laps {
    last: Moment,
    total: Duration,
}

/// The time since the last lap, and when it ended.
pub struct Lap {
    pub lasted: Duration,
    pub ended: Moment,
}

impl Stopwatch {
    pub fn start(clock: Arc<dyn Clock>, at: Moment) -> Self {
        Self {
            clock,
            laps: Mutex::new(Laps {
                last: at,
                total: Duration::ZERO,
            }),
        }
    }

    /// Ends a lap and starts the next.
    pub fn lap(&self) -> Lap {
        let mut laps = lock(&self.laps);
        let ended = self.clock.now();
        let lasted = time_between(laps.last, ended);
        laps.last = ended;
        laps.total += lasted;
        Lap { lasted, ended }
    }

    /// The time since the start, with the lap that hasn't ended.
    pub fn total(&self) -> Duration {
        let laps = lock(&self.laps);
        laps.total + time_between(laps.last, self.clock.now())
    }
}

fn time_between(earlier: Moment, later: Moment) -> Duration {
    game::time_passed(
        later.timer.saturating_sub(earlier.timer),
        later.calendar.saturating_sub(earlier.calendar),
    )
}
