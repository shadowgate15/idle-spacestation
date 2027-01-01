//! What the player is told about their save.

const OUT_OF_REACH: &str =
    "I can't reach the place my save is kept. This is another station, and it won't be saved.";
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
    /// What was wrong with the save that had to be replaced. It waits while saving doesn't work,
    /// because until then nothing has been replaced.
    replaced: Option<String>,
    trouble: Option<&'static str>,
    /// The standing that the player was last told about.
    told: Standing,
}

impl Notice {
    /// Starts with what was wrong with the save, if it has to be replaced.
    pub fn new(replaced: Option<String>) -> Self {
        Self {
            replaced,
            trouble: None,
            told: Standing::Working,
        }
    }

    /// Tells the player when saving stops working, once, and takes it back when it works again.
    pub fn tell(&mut self, standing: Standing) -> Option<String> {
        let told = std::mem::replace(&mut self.told, standing);
        if told != standing {
            self.trouble = standing.notice();
        }
        match standing {
            Standing::Working => self.replaced.clone(),
            _ => self.trouble.map(str::to_string),
        }
    }

    pub fn dismiss(&mut self) {
        match self.told {
            Standing::Working => self.replaced = None,
            _ => self.trouble = None,
        }
    }
}
