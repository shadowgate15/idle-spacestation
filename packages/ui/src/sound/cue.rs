//! Which of the things that happen make a sound.

use std::time::Duration;

use game::Event;
use serde::Serialize;
use web_time::Instant;

/// A shortage that comes and goes makes each of its sounds at most this often.
const SHORTAGE_REPEATS_AFTER: Duration = Duration::from_secs(30);

/// A shortage so soon after something at least as important counts as the same moment.
const SAME_MOMENT: Duration = Duration::from_secs(2);

/// Events are taken several times a second. After a gap longer than this the computer was asleep
/// or the game stalled, so whatever is reported then is old news.
const LONGEST_GAP: Duration = Duration::from_secs(5);

/// A short sound that marks an event, the most important first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Cue {
    Milestone,
    ShortageStarted,
    ServiceOnline,
    ShortageCleared,
    Upgrade,
}

impl Cue {
    /// Crew arrive too often to have a sound, and an offer always comes with something else.
    fn of(event: Event) -> Option<Self> {
        match event {
            Event::FirstFullBalance | Event::CrewMilestone | Event::AutomationBought => {
                Some(Self::Milestone)
            }
            Event::ShortageStarted(_) => Some(Self::ShortageStarted),
            Event::ShortageCleared(_) => Some(Self::ShortageCleared),
            Event::BroughtOnline(_) => Some(Self::ServiceOnline),
            Event::Upgraded(_) => Some(Self::Upgrade),
            Event::Woke
            | Event::FoundCrew
            | Event::Offered(_)
            | Event::Arrived
            | Event::AutomationOffered => None,
        }
    }
}

/// Picks the cue for what has just happened.
#[derive(Default)]
pub struct CuePicker {
    /// When events were last taken, or `None` before the first time.
    last_taken: Option<Instant>,
    /// When each shortage last made each of its sounds.
    shortages_heard: Vec<(Event, Instant)>,
    last_heard: Option<(Cue, Instant)>,
}

impl CuePicker {
    /// The one cue to play for these events, if any. Call it each time events are taken, even when
    /// there are none.
    pub fn pick(&mut self, events: Vec<Event>, now: Instant) -> Option<Cue> {
        let since_last = self.last_taken.replace(now).map(|last| now - last);
        // The first events are from before the player joined.
        if since_last.is_none_or(|gap| gap > LONGEST_GAP) {
            return None;
        }

        self.shortages_heard
            .retain(|&(_, heard)| now - heard < SHORTAGE_REPEATS_AFTER);
        let (cue, event) = events
            .into_iter()
            .filter(|event| self.shortages_heard.iter().all(|(heard, _)| heard != event))
            .filter_map(|event| Some((Cue::of(event)?, event)))
            .min()?;
        // The player's own doing, and a milestone, are always heard.
        if matches!(cue, Cue::ShortageStarted | Cue::ShortageCleared) {
            if self
                .last_heard
                .is_some_and(|(last, heard)| last <= cue && now - heard < SAME_MOMENT)
            {
                return None;
            }
            self.shortages_heard.push((event, now));
        }
        self.last_heard = Some((cue, now));
        Some(cue)
    }
}
