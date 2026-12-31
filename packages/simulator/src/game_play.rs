//! Playing a game and recording it.

use std::time::Duration;

use game::{AutomationView, Part, Station};
use serde::{Deserialize, Serialize};

use crate::{
    player::{Player, Presses},
    prospects::{is_affordable, is_thriving, levels, operation, Levels, Prospects},
};

/// How many upgrades of each of [`PARTS`](crate::PARTS) were bought.
pub type Upgrades = [u64; 4];

/// Something new that a player reaches once in a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Milestone {
    LifeSupport,
    Cooling,
    FullBalance,
    Automation,
    FiftyCrew,
}

impl Milestone {
    pub const ALL: [Self; 5] = [
        Self::LifeSupport,
        Self::Cooling,
        Self::FullBalance,
        Self::Automation,
        Self::FiftyCrew,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::LifeSupport => "Life support online",
            Self::Cooling => "Cooling online",
            Self::FullBalance => "First full balance",
            Self::Automation => "Crew placement automated",
            Self::FiftyCrew => "50 crew",
        }
    }

    fn is_reached(self, station: &Station) -> bool {
        match self {
            Self::LifeSupport => operation(station, game::Service::LifeSupport).is_some(),
            Self::Cooling => operation(station, game::Service::Cooling).is_some(),
            Self::FullBalance => is_thriving(station),
            Self::Automation => matches!(
                station.view().automation,
                Some(AutomationView::Bought { .. })
            ),
            Self::FiftyCrew => station.view().crew.headcount >= 50,
        }
    }
}

/// What there was to decide at a look.
#[derive(Clone, Debug)]
pub struct Choice {
    /// The upgrades worth buying, whether or not they are affordable.
    pub sensible: Vec<Part>,
    pub can_afford_one: bool,
    /// The part that has to grow next.
    pub bottleneck: Part,
}

/// One look at the screen: what the player did, and how things stood until the next look.
#[derive(Clone, Debug)]
pub struct Look {
    /// The time since the station woke.
    pub at: Duration,
    /// How long until the next look.
    pub lasts: Duration,
    pub is_watching: bool,
    pub presses: Presses,
    pub bought: Upgrades,
    /// What was worth buying after the player acted, unless nobody asked.
    pub choice: Option<Choice>,
    /// Materials made each second, at the end of the look.
    pub rate: f64,
    /// All the Materials made so far, at the end of the look.
    pub made: f64,
    pub levels: Levels,
    pub crew: u64,
    pub reached: Vec<Milestone>,
}

/// Plays a station that has just woken for this long. Working out what was worth buying at every
/// look takes most of the time, so only do it when it is measured.
pub fn play(
    station: &mut Station,
    player: &mut dyn Player,
    prospects: &mut Prospects,
    length: Duration,
    judges_purchases: bool,
) -> Vec<Look> {
    let mut looks: Vec<Look> = Vec::new();
    let mut now = Duration::ZERO;
    let mut made = 0.0;
    while now < length {
        let before = levels(station);
        let presses = player.act(station, prospects, now);
        let levels = levels(station);
        let choice = judges_purchases.then(|| {
            let outlook = prospects.outlook(station);
            Choice {
                can_afford_one: outlook
                    .sensible
                    .iter()
                    .any(|&part| is_affordable(station, part)),
                sensible: outlook.sensible,
                bottleneck: outlook.bottleneck,
            }
        });

        let lasts = player.next_look(now).min(length - now);
        let is_watching = player.is_watching(now);
        let stock = station.view().materials.stock;
        if is_watching {
            station.advance(lasts);
        } else {
            station.advance_through_absence(lasts);
        }
        let view = station.view();
        made += view.materials.stock - stock;
        let reached = Milestone::ALL
            .into_iter()
            .filter(|milestone| milestone.is_reached(station))
            .collect();
        looks.push(Look {
            at: now,
            lasts,
            is_watching,
            presses,
            // A service starts at the first level without an upgrade.
            bought: std::array::from_fn(|index| {
                levels[index] - before[index].max(1).min(levels[index])
            }),
            choice,
            rate: view.materials.rate,
            made,
            levels,
            crew: view.crew.headcount,
            reached,
        });
        now += lasts;
    }
    looks
}

/// How long a player who starts paying attention takes to get every service running fully, or
/// `None` if that takes longer than `patience`.
pub(crate) fn time_to_recover(
    station: &mut Station,
    player: &mut dyn Player,
    prospects: &mut Prospects,
    patience: Duration,
) -> Option<Duration> {
    let mut taken = Duration::ZERO;
    while taken <= patience {
        player.act(station, prospects, taken);
        if is_thriving(station) {
            return Some(taken);
        }
        let wait = player.next_look(taken);
        station.advance(wait);
        taken += wait;
    }
    None
}
