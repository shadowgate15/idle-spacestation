//! The simulated players. Each does only what the screen offers, and judges it by what the screen
//! shows and by what [`Prospects`] says an upgrade would lead to.

use std::time::Duration;

use game::{
    another_name, Action, AutomationView, ConstructionView, Part, PowerLimit, Service, Stage,
    Station,
};

use crate::prospects::{
    best_order, cost_of_stages_left, crew_needed, is_affordable, is_stage_next, levels,
    next_upgrade, operation, price, stage_time_left, stage_under_way, with_stage_started, Levels,
    Prospects, Purchase, PARTS, SERVICES,
};

/// How often a player who is watching looks at the screen and acts.
const LOOK_EVERY: Duration = Duration::from_secs(5);
// The buttons in `packages/ui/src/crew_control.rs`: one more or fewer, as many as fit, and ten fewer.
const FILL: u64 = u64::MAX;
const LARGE_STEP: u64 = 10;
/// The screen offers the large step only for services that need more crew than this.
const LARGE_STEP_ABOVE: u64 = 10;

/// Every service that a careless player may give crew and power to once there is a new station to
/// build.
const PLACES: [Service; 4] = [
    Service::LifeSupport,
    Service::Cooling,
    Service::Fabrication,
    Service::Construction,
];

/// How often the player used the crew and power controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Presses {
    pub crew: u64,
    pub power: u64,
}

/// A way of playing.
pub trait Player {
    /// Does everything the player does at one look, and says how often they used the controls.
    /// `now` is the time since the station woke.
    fn act(&mut self, station: &mut Station, prospects: &mut Prospects, now: Duration) -> Presses;

    /// How long until they look again.
    fn next_look(&self, _now: Duration) -> Duration {
        LOOK_EVERY
    }

    /// Whether they are at the screen until they look again.
    fn is_watching(&self, _now: Duration) -> bool {
        true
    }
}

/// Places crew well, moving as few as it takes.
#[derive(Default)]
struct Placement {
    /// The levels, headcount and stage under way that crew were last placed for.
    placed_for: Option<(Levels, u64, Option<Stage>)>,
}

impl Placement {
    /// Launches the new station, or buys automation, or else buys the first affordable purchase that
    /// is `wanted` and staffs it. A person needs a look for each, so it does only one.
    fn tend_and_buy(
        &mut self,
        station: &mut Station,
        wanted: impl FnOnce(&Station) -> Vec<Purchase>,
    ) -> Presses {
        let mut presses = self.tend(station);
        if launch(station) {
            return presses;
        }
        if is_automation_worthwhile(station) {
            station
                .apply(Action::BuyAutomation)
                .expect("it is affordable");
            return presses;
        }
        let affordable = wanted(station)
            .into_iter()
            .find(|&purchase| is_affordable(station, purchase));
        if let Some(purchase) = affordable {
            station.apply(purchase.action()).expect("it is affordable");
            let more = self.tend(station);
            presses.crew += more.crew;
            presses.power += more.power;
        }
        presses
    }

    fn tend(&mut self, station: &mut Station) -> Presses {
        for service in SERVICES.into_iter().chain([Service::Construction]) {
            _ = station.apply(Action::BringOnline { service });
        }
        Presses {
            crew: self.place_crew(station),
            power: trim_power(station),
        }
    }

    /// Says how many presses it took.
    fn place_crew(&mut self, station: &mut Station) -> u64 {
        if is_automated(station) {
            return 0;
        }
        let headcount = station.view().crew.headcount;
        let situation = Some((levels(station), headcount, stage_under_way(station)));
        if self.placed_for == situation {
            return 0;
        }
        let order = if crew_needed(station) <= headcount {
            SERVICES
        } else {
            best_order(station)
        };
        // A stage gets whoever the station can spare.
        let [first, second, third] = order;
        let order = [first, second, third, Service::Construction];
        let mut left = headcount;
        let wanted = order.map(|service| {
            let needed = crew_needed_at(station, service);
            let given = needed.min(left);
            left -= given;
            (service, given, needed)
        });
        let mut presses = 0;
        for (service, target, needed) in wanted {
            presses += remove_down_to(station, service, target, needed);
        }
        for (service, target, needed) in wanted {
            presses += assign_up_to(station, service, target, needed);
        }
        self.placed_for = situation;
        presses
    }
}

/// Automation saves work rather than making Materials, so a player buys it once it costs no more
/// than fabrication's next upgrade.
fn is_automation_worthwhile(station: &Station) -> bool {
    let Some(AutomationView::Offered { cost, missing, .. }) = station.view().automation else {
        return false;
    };
    let fabrication = next_upgrade(station, Part::Service(Service::Fabrication));
    missing.is_empty() && fabrication.is_some_and(|upgrade| price(&cost) <= price(&upgrade.cost))
}

fn is_automated(station: &Station) -> bool {
    let automation = station.view().automation;
    matches!(automation, Some(AutomationView::Bought { is_on: true, .. }))
}

/// Launches the new station if it is ready, under the name that the screen suggests.
fn launch(station: &mut Station) -> bool {
    let view = station.view();
    let is_ready = view.construction == Some(ConstructionView::ReadyToLaunch);
    let name = another_name(0, &view.name);
    is_ready && station.apply(Action::Launch { name }).is_ok()
}

/// While power is short, keeps services from drawing power that they have too few crew to use, and
/// construction from drawing any that the others need. Says how many limits it changed.
fn trim_power(station: &mut Station) -> u64 {
    let view = station.view();
    let running: Vec<_> = view
        .services
        .iter()
        .filter_map(|service| Some((service, operation(station, service.service)?)))
        .collect();
    let needed: f64 = running
        .iter()
        .map(|(service, _)| service.power_needed)
        .sum();
    let is_short = needed > view.power.generated;
    let mut spare = view.power.generated;
    let mut changed = 0;
    // Construction comes last.
    for (service, now) in running {
        let limit = if is_short {
            let share = now.crew as f64 / service.crew_needed as f64;
            let mut steps = (share * 100.0 / f64::from(PowerLimit::STEP_PERCENT)).ceil() as u8;
            if service.service == Service::Construction {
                let share = (spare / service.power_needed).clamp(0.0, 1.0);
                let spared = share * 100.0 / f64::from(PowerLimit::STEP_PERCENT);
                steps = steps.min(spared.floor() as u8);
            }
            PowerLimit::from_percent(steps * PowerLimit::STEP_PERCENT).expect("a whole step")
        } else {
            PowerLimit::FULL
        };
        spare -= service.power_needed * limit.fraction();
        if now.power_limit != limit {
            let service = service.service;
            _ = station.apply(Action::LimitPower { service, limit });
            changed += 1;
        }
    }
    changed
}

/// The crew an online service needs to run fully, or 0 for any other.
fn crew_needed_at(station: &Station, service: Service) -> u64 {
    if operation(station, service).is_none() {
        return 0;
    }
    let view = station.view();
    view.service(service).map_or(0, |view| view.crew_needed)
}

fn crew_at(station: &Station, service: Service) -> u64 {
    operation(station, service).map_or(0, |operation| operation.crew)
}

fn remove_down_to(station: &mut Station, service: Service, target: u64, needed: u64) -> u64 {
    let mut presses = 0;
    while crew_at(station, service) > target {
        let surplus = crew_at(station, service) - target;
        let is_large = needed > LARGE_STEP_ABOVE && (surplus >= LARGE_STEP || target == 0);
        let count = if is_large { LARGE_STEP } else { 1 };
        let action = Action::RemoveCrew { service, count };
        station.apply(action).expect("someone works there");
        presses += 1;
    }
    presses
}

fn assign_up_to(station: &mut Station, service: Service, target: u64, needed: u64) -> u64 {
    let mut presses = 0;
    while crew_at(station, service) < target {
        let missing = target - crew_at(station, service);
        // Filling stops by itself at what the service needs or who is unassigned.
        let fills = target == needed || missing >= station.view().crew.unassigned;
        let count = if fills { FILL } else { 1 };
        let action = Action::AssignCrew { service, count };
        station.apply(action).expect("enough crew are unassigned");
        presses += 1;
    }
    presses
}

/// What a player who plans ahead would spend Materials on. Before there is anything to build it is
/// whatever pays for itself soonest. From then on it is what the build needs next, except for
/// upgrades that let them pay for the whole build no later. The screen shows what every stage costs.
fn planned(station: &Station, prospects: &mut Prospects) -> Vec<Purchase> {
    let outlook = prospects.outlook(station);
    let upgrades = |parts: Vec<Part>| parts.into_iter().map(Purchase::Upgrade).collect();
    let is_next = is_stage_next(station);
    // A stage is of no use without what it needs, so they plan for both.
    let building = if is_next {
        with_stage_started(station)
    } else {
        station.clone()
    };
    let support = prospects.support(&building);
    let support_cost = support.as_ref().map_or(0.0, |support| support.cost);
    let stages_cost = cost_of_stages_left(station);
    // What the build needs next, and how long until there is more to pay for.
    let (needed, not_before) = if is_next {
        (vec![Purchase::Stage], 0.0)
    } else if let Some(support) = support {
        (upgrades(support.parts), 0.0)
    } else if stages_cost > 0.0 {
        let left = stage_time_left(station).map_or(0.0, |left| left.as_secs_f64());
        (Vec::new(), left)
    } else {
        return upgrades(outlook.best);
    };
    let materials = station.view().materials;
    let extra = prospects.best_cost(&building, &outlook) - support_cost;
    let missing = stages_cost + support_cost - materials.stock;
    let without = (missing / materials.rate).max(not_before);
    let with = (missing + extra) / (materials.rate + outlook.best_gain);
    if with <= without {
        upgrades(outlook.best)
    } else {
        needed
    }
}

/// Plans ahead: saves for whatever pays for itself soonest, counting what has to grow with it, and
/// builds the new station as soon as that allows.
#[derive(Default)]
pub struct Planner {
    placement: Placement,
}

impl Player for Planner {
    fn act(&mut self, station: &mut Station, prospects: &mut Prospects, _now: Duration) -> Presses {
        self.placement
            .tend_and_buy(station, |station| planned(station, prospects))
    }
}

/// Buys the first sensible upgrade they can afford, without saving for a better one. The new
/// station's stages are all they save for, and they do so as soon as one can be started.
#[derive(Default)]
pub struct Eager {
    placement: Placement,
}

impl Player for Eager {
    fn act(&mut self, station: &mut Station, prospects: &mut Prospects, _now: Duration) -> Presses {
        self.placement.tend_and_buy(station, |station| {
            if is_stage_next(station) {
                return vec![Purchase::Stage];
            }
            // Whatever a stage under way still needs comes first.
            let support = prospects
                .support(station)
                .map_or(Vec::new(), |one| one.parts);
            let sensible = prospects.sensible_purchases(station);
            support
                .into_iter()
                .map(Purchase::Upgrade)
                .chain(sensible)
                .collect()
        })
    }
}

/// Plans ahead, but is only there for a few short visits a day. The game is closed in between.
#[derive(Default)]
pub struct CheckIn {
    planner: Planner,
}

impl CheckIn {
    const HOUR: Duration = Duration::from_secs(3_600);
    const VISIT: Duration = Duration::from_secs(600);
    /// The hours of the day at which a visit starts, which leaves a night's gap.
    const VISITS: [u32; 4] = [0, 5, 10, 15];

    fn time_of_day(now: Duration) -> Duration {
        Duration::from_secs(now.as_secs() % (24 * 3_600))
    }
}

impl Player for CheckIn {
    fn act(&mut self, station: &mut Station, prospects: &mut Prospects, now: Duration) -> Presses {
        if self.is_watching(now) {
            self.planner.act(station, prospects, now)
        } else {
            Presses::default()
        }
    }

    fn is_watching(&self, now: Duration) -> bool {
        let time = Self::time_of_day(now);
        Self::VISITS
            .iter()
            .any(|&hour| (Self::HOUR * hour..Self::HOUR * hour + Self::VISIT).contains(&time))
    }

    fn next_look(&self, now: Duration) -> Duration {
        if self.is_watching(now) {
            LOOK_EVERY
        } else {
            // Visits start on a multiple of this.
            Self::VISIT
        }
    }
}

/// Does anything at any time, whether or not it helps. Most have a part they like to upgrade.
pub struct Careless {
    favorite: Option<Part>,
    choices: Choices,
}

impl Careless {
    /// The same seed always plays the same way.
    pub fn new(seed: u64) -> Self {
        // Spreads neighboring seeds apart, and is never 0, which xorshift can't leave.
        let favorite = seed as usize % (PARTS.len() + 1);
        Self {
            favorite: PARTS.get(favorite).copied(),
            choices: Choices(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
        }
    }
}

impl Player for Careless {
    fn act(&mut self, station: &mut Station, _: &mut Prospects, _now: Duration) -> Presses {
        // Until there is a new station to build, they play as if there would never be one.
        let can_build = station.view().construction.is_some();
        if can_build && self.choices.below(10) == 0 {
            let service = Service::Construction;
            _ = station.apply(Action::BringOnline { service });
            _ = station.apply(Action::StartStage);
            launch(station);
            return Presses::default();
        }
        let service = if can_build {
            self.choices.one_of(&PLACES)
        } else {
            self.choices.one_of(&SERVICES)
        };
        let assigned = self.choices.one_of(&[1, FILL]);
        let removed = if crew_needed_at(station, service) > LARGE_STEP_ABOVE {
            self.choices.one_of(&[1, LARGE_STEP])
        } else {
            1
        };
        let part = match self.favorite {
            Some(part) if self.choices.below(4) > 0 => part,
            _ => self.choices.one_of(&PARTS),
        };
        let percent = self.choices.one_of(&[0, 10, 50, 100, 100]);
        let limit = PowerLimit::from_percent(percent).expect("a multiple of ten");
        let action = match self.choices.below(9) {
            0 => Action::BringOnline { service },
            1..=3 => Action::AssignCrew {
                service,
                count: assigned,
            },
            4 => Action::RemoveCrew {
                service,
                count: removed,
            },
            5 => Action::LimitPower { service, limit },
            _ => Action::Upgrade { part },
        };
        // Being refused is part of careless play.
        let worked = u64::from(station.apply(action).is_ok());
        match action {
            Action::AssignCrew { .. } | Action::RemoveCrew { .. } => Presses {
                crew: worked,
                power: 0,
            },
            Action::LimitPower { .. } => Presses {
                crew: 0,
                power: worked,
            },
            _ => Presses::default(),
        }
    }
}

/// Repeatable choices, by xorshift.
struct Choices(u64);

impl Choices {
    fn below(&mut self, count: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) % count
    }

    fn one_of<T: Copy>(&mut self, options: &[T]) -> T {
        options[self.below(options.len() as u64) as usize]
    }
}
