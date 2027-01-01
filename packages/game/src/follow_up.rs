//! What follows when something happens to the station: hints, then offers, then crew placement.
//!
//! Whatever changes the station says what happened, and only this decides what comes of it.

use crate::station::Station;

/// Something that hints, offers or crew placement may follow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Happening {
    /// The player did something that was allowed.
    PlayerActed,
    CrewArrived,
    StageFinished,
    /// A time step is over, and what it brought has been noticed.
    TimePassed,
    /// The station was resumed. An earlier build may have saved it before giving a hint or making an
    /// offer that this one would have, or have been tuned so that it needed its crew elsewhere.
    Loaded,
}

impl Happening {
    /// Whether life support and cooling can be offered now. They never are because time passes, or
    /// a station that needs both would be offered them moments apart, and the player is to meet them
    /// one at a time.
    fn may_offer_life_support_or_cooling(self) -> bool {
        match self {
            Self::PlayerActed | Self::Loaded => true,
            Self::CrewArrived | Self::StageFinished | Self::TimePassed => false,
        }
    }

    /// Whether there may be more or fewer crew now, or other needs for them. Hints, the offer of
    /// construction and crew placement depend on nothing else. Time passing by itself changes
    /// neither, and it happens too often to look every time.
    fn may_affect_crew(self) -> bool {
        match self {
            Self::PlayerActed | Self::CrewArrived | Self::StageFinished | Self::Loaded => true,
            Self::TimePassed => false,
        }
    }
}

impl Station {
    /// Does everything that follows from what just happened. What happened has to be logged before
    /// this, so that its line comes first.
    pub(crate) fn follow_up(&mut self, happening: Happening) {
        let may_affect_crew = happening.may_affect_crew();
        // Hints come first, so that what they hint at isn't offered before them.
        if may_affect_crew {
            self.hint_at_launching();
        }
        if happening.may_offer_life_support_or_cooling() {
            self.offer_life_support_or_cooling();
        }
        if may_affect_crew {
            self.offer_construction();
        }
        self.offer_automation();
        if may_affect_crew {
            self.place_crew();
        }
    }
}
