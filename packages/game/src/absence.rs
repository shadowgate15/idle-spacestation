//! What happens while the player is away. The station runs exactly as it does otherwise; this only
//! adds what there is to tell the player when they return.

use std::time::Duration;

use crate::{station::Station, tuning};

/// What the station did during a stretch of time when the player was away.
#[derive(Clone, Debug, PartialEq)]
pub struct Absence {
    pub lasted: Duration,
    pub materials_made: f64,
    pub crew_arrived: u64,
}

impl Absence {
    /// This absence and a later one, told as one.
    pub fn and(self, later: Self) -> Self {
        Self {
            lasted: self.lasted + later.lasted,
            materials_made: self.materials_made + later.materials_made,
            crew_arrived: self.crew_arrived + later.crew_arrived,
        }
    }

    /// What the station has to say about it, in its own voice.
    pub fn remark(&self) -> &'static str {
        if self.materials_made > 0.0 {
            "I kept working. I touched nothing I wasn't supposed to."
        } else {
            "I made nothing. I had been hoping for instructions."
        }
    }
}

impl Station {
    /// Runs the station for time that the player was away. It returns nothing when that was too
    /// short to be worth telling them about.
    pub fn advance_through_absence(&mut self, lasted: Duration) -> Option<Absence> {
        let (materials, headcount) = (self.materials, self.headcount);
        self.advance(lasted);
        (lasted >= tuning::SHORTEST_ABSENCE_MENTIONED).then(|| Absence {
            lasted,
            // Nothing is spent and nobody leaves while the player is away.
            materials_made: self.materials - materials,
            crew_arrived: self.headcount - headcount,
        })
    }
}
