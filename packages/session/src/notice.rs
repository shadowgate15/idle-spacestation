//! What the player is told about their save.

const OUT_OF_REACH: &str =
    "I can't reach the place my save is kept. This is a new station, and it won't be saved.";
const NOT_SAVING: &str =
    "I can't save. I will keep trying, but if you close me now, anything since my last save is lost.";
const TAKEN_OVER: &str =
    "A newer copy of me is open, and it has my save. Nothing that happens here is saved any more.";

/// How saving the station is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Working,
    /// The last save failed, and the next may not.
    Failing,
    /// The save couldn't be read. It may be a good one that is only out of reach for now, so it is
    /// never replaced.
    OutOfReach,
    /// Another copy of the game has saved since this one did, or one of a newer version has since
    /// this one opened. It was opened later, so the save is its own from then on.
    TakenOver,
}

impl Standing {
    /// What the player needs to be told about it.
    fn notice(self) -> Option<&'static str> {
        match self {
            Standing::Working => None,
            Standing::Failing => Some(NOT_SAVING),
            Standing::OutOfReach => Some(OUT_OF_REACH),
            Standing::TakenOver => Some(TAKEN_OVER),
        }
    }
}

/// What the player is being told, until they dismiss it.
pub struct Notice {
    text: Option<String>,
    /// The standing that the player was last told about.
    told: Standing,
}

impl Notice {
    /// Starts with what was wrong with the save, if it has to be replaced.
    pub fn new(text: Option<String>) -> Self {
        Self {
            text,
            told: Standing::Working,
        }
    }

    /// Tells the player when saving stops working, once, and takes it back when it works again.
    pub fn tell(&mut self, standing: Standing) -> Option<String> {
        let told = std::mem::replace(&mut self.told, standing);
        if told != standing {
            self.text = standing.notice().map(str::to_string);
        }
        self.text.clone()
    }

    pub fn dismiss(&mut self) {
        self.text = None;
    }
}
