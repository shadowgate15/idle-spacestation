//! What each upgrade would lead to, as a careful player could work out from the screen.
//!
//! It is found by trying the upgrade on a copy of the station, so it keeps up with the rules.

use std::{collections::HashMap, time::Duration};

use game::{
    Action, Operation, Part, PowerLimit, ReactorCooling, ResourceAmount, Service, ServiceCondition,
    Stage, StageCondition, StageView, Station, UpgradeView, View,
};

/// In the order a player deals with them: room first, then power, then Materials.
pub const PARTS: [Part; 4] = [
    Part::Service(Service::LifeSupport),
    Part::Service(Service::Cooling),
    Part::Reactor,
    FABRICATION,
];
pub(crate) const SERVICES: [Service; 3] =
    [Service::LifeSupport, Service::Cooling, Service::Fabrication];
const FABRICATION: Part = Part::Service(Service::Fabrication);

/// Long enough for crew to arrive and the reactor's output to settle.
const SETTLING: Duration = Duration::from_secs(60);
/// An upgrade that adds less than this share to the Materials rate isn't worth buying for it.
const WORTHWHILE_GAIN: f64 = 0.01;
/// The most upgrades a player considers buying to make way for one of fabrication's.
const MOST_MAKING_WAY: usize = 12;
/// The same for a stage of the new station, which needs far more than one upgrade does.
const MOST_SUPPORTING_A_STAGE: usize = 60;

/// Something to spend Materials on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Upgrade(Part),
    /// The next stage of the new station.
    Stage,
}

/// The level of each of `PARTS`, or 0 for a service that isn't online.
pub(crate) type Levels = [u64; 4];

/// How a station does once everyone there is room for has arrived and is well placed.
struct Settled {
    station: Station,
    is_thriving: bool,
    /// Worked out when it is first needed, since it takes several tries when crew are short.
    rate: Option<f64>,
}

/// What is worth buying at some levels, whether or not it is affordable.
#[derive(Clone)]
pub struct Outlook {
    /// The upgrades that raise the Materials rate, alone or by making way for fabrication's next.
    pub sensible: Vec<Part>,
    /// The part that has to grow next.
    pub bottleneck: Part,
    /// What a player who plans ahead saves for, in the order they'd rather buy it.
    pub best: Vec<Part>,
    /// Everything that `best` is part of, and what that adds to the Materials made each second.
    best_plan: Levels,
    pub(crate) best_gain: f64,
}

/// The upgrades that would let the stage under way run fully beside everything else.
#[derive(Clone)]
pub(crate) struct Support {
    pub parts: Vec<Part>,
    pub cost: f64,
}

/// What has to run fully once a set of upgrades has been bought: only what keeps the station going,
/// or the stage under way as well.
#[derive(Clone, Copy, PartialEq)]
enum Aim {
    Station,
    Stage,
}

/// Upgrades tried on a copy of the station.
#[derive(PartialEq, Eq, Hash)]
enum Trial {
    /// From these levels, this many more of each.
    Station(Levels, Levels),
    /// With a stage under way as well, up to these levels. It takes dozens of upgrades to support
    /// one, so the ones tried before the last purchase are worth keeping.
    Stage(Stage, Levels),
}

/// Remembers what it has worked out, since it depends on little but the levels.
#[derive(Default)]
pub struct Prospects {
    settled: HashMap<Trial, Settled>,
    costs: HashMap<(Part, u64), f64>,
    outlooks: HashMap<Levels, Outlook>,
    supports: HashMap<(Levels, Levels, Stage), Option<Levels>>,
}

impl Prospects {
    pub fn outlook(&mut self, station: &Station) -> Outlook {
        let levels = levels(station);
        if let Some(outlook) = self.outlooks.get(&levels) {
            return outlook.clone();
        }
        let outlook = self.work_out(station, levels);
        self.outlooks.insert(levels, outlook.clone());
        outlook
    }

    /// What the stage under way still needs from the rest of the station, or `None` when there is
    /// no stage under way or it already has all it needs.
    pub(crate) fn support(&mut self, station: &Station) -> Option<Support> {
        let plan = self.supporting(station, [0; 4])?;
        let mut parts: Vec<Part> = parts_in(plan).collect();
        // What the stage has least of comes first, since the other would be of no use alone.
        let now = &self.settled(station, [0; 4], Aim::Stage).station.view();
        if let Some(stage) = now.service(Service::Construction) {
            let crew = operation_in(now, Service::Construction).map_or(0, |one| one.crew);
            let crew = crew as f64 / stage.crew_needed as f64;
            let power = 1.0 - now.power.shortfall / stage.power_needed;
            if power < crew {
                parts.sort_by_key(|&part| part == Part::Service(Service::LifeSupport));
            }
        }
        (!parts.is_empty()).then(|| Support {
            parts,
            cost: self.cost(station, levels(station), plan),
        })
    }

    /// What it costs to buy the best plan without leaving the stage under way, if there is one, with
    /// less than it needs. The crew and power that the plan takes from it have to be made up for.
    pub(crate) fn best_cost(&mut self, station: &Station, outlook: &Outlook) -> f64 {
        let mut plan = outlook.best_plan;
        if stage_under_way(station).is_some() {
            let Some(supporting) = self.supporting(station, plan) else {
                return f64::INFINITY;
            };
            plan = supporting;
        }
        self.cost(station, levels(station), plan)
    }

    /// The given upgrades, with those that let the stage under way run fully after them. It is
    /// `None` when there is no such stage or it would take too many.
    fn supporting(&mut self, station: &Station, bought: Levels) -> Option<Levels> {
        let levels = levels(station);
        let key = (levels, bought, stage_under_way(station)?);
        if let Some(&plan) = self.supports.get(&key) {
            return plan;
        }
        let plan = self.making_way_for(Aim::Stage, station, levels, bought);
        self.supports.insert(key, plan);
        plan
    }

    /// Everything worth spending Materials on, whether or not it is affordable. A stage is, since
    /// it is what the station grows for, and so is whatever lets one run fully.
    pub fn sensible_purchases(&mut self, station: &Station) -> Vec<Purchase> {
        let mut parts = self.outlook(station).sensible;
        for part in self.support(station).map_or(Vec::new(), |one| one.parts) {
            if !parts.contains(&part) {
                parts.push(part);
            }
        }
        let stage = is_stage_next(station).then_some(Purchase::Stage);
        parts
            .into_iter()
            .map(Purchase::Upgrade)
            .chain(stage)
            .collect()
    }

    fn work_out(&mut self, station: &Station, levels: Levels) -> Outlook {
        let rate = self.rate(station, [0; 4]);

        // Each way to grow, as the upgrades it takes.
        let mut plans: Vec<(Levels, f64)> = Vec::new();
        for (index, &level) in levels.iter().enumerate() {
            if level > 0 {
                let mut alone = [0; 4];
                alone[index] = 1;
                let gain = self.rate(station, alone) - rate;
                if gain > rate * WORTHWHILE_GAIN {
                    plans.push((alone, gain));
                }
            }
        }
        let making_way = self.making_way_for(Aim::Station, station, levels, [0, 0, 0, 1]);
        if let Some(plan) = making_way {
            let gain = self.rate(station, plan) - rate;
            if gain > rate * WORTHWHILE_GAIN {
                plans.push((plan, gain));
            }
        }

        // Fabrication waits for whatever makes way for it, unless it is worth buying anyway.
        let next_in = |plan: Levels| -> Vec<Part> {
            let is_making_way = parts_in(plan).count() > 1;
            parts_in(plan)
                .filter(|&part| !(is_making_way && part == FABRICATION))
                .collect()
        };
        // The time to save for the plan, and then for it to pay for itself.
        let mut payback = |(plan, gain): &(Levels, f64)| {
            let cost = self.cost(station, levels, *plan);
            cost / rate.max(f64::MIN_POSITIVE) + cost / gain
        };
        let paybacks: Vec<f64> = plans.iter().map(&mut payback).collect();
        let best = (0..plans.len())
            .min_by(|&a, &b| paybacks[a].total_cmp(&paybacks[b]))
            .map(|index| plans[index])
            .or_else(|| {
                let plan = making_way?;
                Some((plan, self.rate(station, plan) - rate))
            })
            .unwrap_or(([0, 0, 0, 1], 0.0));
        let (best_plan, best_gain) = best;
        let best = next_in(best_plan);
        let making_way = making_way.map(next_in);
        Outlook {
            sensible: PARTS
                .into_iter()
                .filter(|part| plans.iter().any(|&(plan, _)| next_in(plan).contains(part)))
                .collect(),
            bottleneck: making_way.as_ref().unwrap_or(&best)[0],
            best,
            best_plan,
            best_gain,
        }
    }

    /// The given upgrades, with the cheapest ones that let everything run fully after them, or
    /// `None` when it would take too many.
    fn making_way_for(
        &mut self,
        aim: Aim,
        station: &Station,
        levels: Levels,
        bought: Levels,
    ) -> Option<Levels> {
        // More power can come from either, and which is cheaper depends on what both would need.
        [Part::Service(Service::Cooling), Part::Reactor]
            .into_iter()
            .filter_map(|preferred| {
                let plan = self.making_way_with(aim, station, bought, preferred)?;
                Some((self.cost(station, levels, plan), plan))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, plan)| plan)
    }

    /// Adds whatever the station would be short of until nothing is, then leaves out what turned
    /// out not to be needed.
    fn making_way_with(
        &mut self,
        aim: Aim,
        station: &Station,
        bought: Levels,
        preferred: Part,
    ) -> Option<Levels> {
        let index_of = |part| PARTS.iter().position(|&one| one == part).unwrap();
        let mut plan = bought;
        let most = match aim {
            Aim::Station => MOST_MAKING_WAY,
            Aim::Stage => MOST_SUPPORTING_A_STAGE,
        };
        for _ in 0..=most {
            let settled = self.settled(station, plan, aim);
            if !settled.is_thriving {
                let view = settled.station.view();
                let missing = if view.power.shortfall == 0.0 {
                    Part::Service(Service::LifeSupport)
                } else if view.reactor.cooling == ReactorCooling::HoldingBack {
                    preferred
                } else {
                    Part::Reactor
                };
                plan[index_of(missing)] += 1;
                continue;
            }
            for index in 0..index_of(FABRICATION) {
                while plan[index] > bought[index] {
                    let mut fewer = plan;
                    fewer[index] -= 1;
                    if !self.settled(station, fewer, aim).is_thriving {
                        break;
                    }
                    plan = fewer;
                }
            }
            return Some(plan);
        }
        None
    }

    fn cost(&mut self, station: &Station, levels: Levels, plan: Levels) -> f64 {
        let mut total = 0.0;
        for (index, part) in PARTS.into_iter().enumerate() {
            for level in levels[index]..levels[index] + plan[index] {
                total += *self.costs.entry((part, level)).or_insert_with(|| {
                    let mut tried = with_endless_materials(station);
                    while level_of(&tried.view(), part) < level {
                        tried.apply(Action::Upgrade { part }).unwrap();
                    }
                    price(&next_upgrade(&tried, part).unwrap().cost)
                });
            }
        }
        total
    }

    /// The Materials made each second once the plan has been bought and everything has settled.
    fn rate(&mut self, station: &Station, plan: Levels) -> f64 {
        let settled = self.settled(station, plan, Aim::Station);
        *settled
            .rate
            .get_or_insert_with(|| best_rate(&settled.station, settled.is_thriving))
    }

    /// Only a plan that aims for the stage under way gives it any crew and power.
    fn settled(&mut self, station: &Station, plan: Levels, aim: Aim) -> &mut Settled {
        let levels = levels(station);
        let stage = stage_under_way(station).filter(|_| aim == Aim::Stage);
        let trial = match stage {
            Some(stage) => Trial::Stage(
                stage,
                std::array::from_fn(|index| levels[index] + plan[index]),
            ),
            None => Trial::Station(levels, plan),
        };
        self.settled.entry(trial).or_insert_with(|| {
            let mut tried = with_endless_materials(station);
            for (part, count) in PARTS.into_iter().zip(plan) {
                for _ in 0..count {
                    // A service that isn't online has no upgrade to try.
                    _ = tried.apply(Action::Upgrade { part });
                }
            }
            let mut settled = settle_at_best(tried);
            if stage.is_some() {
                settled.station = with_stage_staffed(settled.station);
                settled.is_thriving =
                    is_thriving(&settled.station) && is_stage_running_fully(&settled.station);
            }
            settled
        })
    }
}

/// The station if it could pay for the next stage and had just done so.
pub(crate) fn with_stage_started(station: &Station) -> Station {
    let mut started = with_endless_materials(station);
    _ = started.apply(Action::StartStage);
    started
}

/// The parts that a plan upgrades.
fn parts_in(plan: Levels) -> impl Iterator<Item = Part> {
    let planned = PARTS.into_iter().zip(plan);
    planned
        .filter(|&(_, count)| count > 0)
        .map(|(part, _)| part)
}

/// Gives the stage under way what the other services leave it, and waits for the effect.
fn with_stage_staffed(mut station: Station) -> Station {
    let service = Service::Construction;
    let limit = PowerLimit::FULL;
    _ = station.apply(Action::LimitPower { service, limit });
    let count = u64::MAX;
    _ = station.apply(Action::AssignCrew { service, count });
    station.advance(SETTLING);
    station
}

/// Also when the stage is finished, since then it needs nothing more.
fn is_stage_running_fully(station: &Station) -> bool {
    operation(station, Service::Construction).is_none_or(|operation| operation.efficiency >= 1.0)
}

fn current_stage(station: &Station) -> Option<StageView> {
    station.view().construction?.current().cloned()
}

pub(crate) fn stage_under_way(station: &Station) -> Option<Stage> {
    let current = current_stage(station)?;
    matches!(current.condition, StageCondition::UnderWay { .. }).then_some(current.stage)
}

/// How long the stage under way takes from now, or `None` when there is none or its work has
/// stopped.
pub(crate) fn stage_time_left(station: &Station) -> Option<Duration> {
    match current_stage(station)?.condition {
        StageCondition::UnderWay { time_left, .. } => time_left,
        _ => None,
    }
}

/// Whether construction waits for the player to start a stage, even one they can't afford yet.
pub(crate) fn is_stage_next(station: &Station) -> bool {
    let view = station.view();
    let construction = view.service(Service::Construction);
    let is_waiting = construction.is_some_and(|one| one.condition == ServiceCondition::Waiting);
    is_waiting && current_stage(station).is_some()
}

/// What the stages that haven't been paid for cost together.
pub(crate) fn cost_of_stages_left(station: &Station) -> f64 {
    let construction = station.view().construction;
    let stages = construction.map_or(Vec::new(), |construction| construction.stages);
    stages
        .iter()
        .filter(|stage| {
            matches!(
                stage.condition,
                StageCondition::Next { .. } | StageCondition::Later
            )
        })
        .map(|stage| price(&stage.cost))
        .sum()
}

fn settle_at_best(mut station: Station) -> Settled {
    loop {
        let before = (online_count(&station), station.view().crew.headcount);
        for service in SERVICES {
            _ = station.apply(Action::BringOnline { service });
        }
        place_all(&mut station, SERVICES);
        station.advance(SETTLING);
        if is_thriving(&station)
            || before == (online_count(&station), station.view().crew.headcount)
        {
            break;
        }
    }
    Settled {
        is_thriving: is_thriving(&station),
        station,
        rate: None,
    }
}

fn best_rate(station: &Station, is_thriving: bool) -> f64 {
    if is_thriving {
        return station.view().materials.rate;
    }
    orders()
        .map(|order| try_order(station, order).view().materials.rate)
        .fold(0.0, f64::max)
}

/// Every order in which services can be given their crew.
fn orders() -> impl Iterator<Item = [Service; 3]> {
    let [first, second, third] = SERVICES;
    [
        [first, second, third],
        [first, third, second],
        [second, first, third],
        [second, third, first],
        [third, first, second],
        [third, second, first],
    ]
    .into_iter()
}

fn try_order(station: &Station, order: [Service; 3]) -> Station {
    let mut tried = station.clone();
    place_all(&mut tried, order);
    tried.advance(SETTLING);
    tried
}

/// The order that brings the most crew the station still needs, and then the most Materials.
pub(crate) fn best_order(station: &Station) -> [Service; 3] {
    let needed = crew_needed(station);
    let score = |order| {
        let view = try_order(station, order).view();
        (view.crew.headcount.min(needed), view.materials.rate)
    };
    let mut best = (SERVICES, score(SERVICES));
    for order in orders().skip(1) {
        let tried = score(order);
        if tried.0 > best.1 .0 || (tried.0 == best.1 .0 && tried.1 > best.1 .1) {
            best = (order, tried);
        }
    }
    best.0
}

/// Leaves construction with nothing, so that a stage under way doesn't hide what the rest can do.
/// Also lifts every power limit, since one that suits where crew are now would hide what moving them
/// can do, and stops automation from putting them back.
fn place_all(station: &mut Station, order: [Service; 3]) {
    // Refused until automation is bought.
    _ = station.apply(Action::SwitchAutomation { is_on: false });
    _ = station.apply(Action::LimitPower {
        service: Service::Construction,
        limit: PowerLimit::from_percent(0).expect("a whole step"),
    });
    _ = station.apply(Action::RemoveCrew {
        service: Service::Construction,
        count: u64::MAX,
    });
    for service in order {
        _ = station.apply(Action::LimitPower {
            service,
            limit: PowerLimit::FULL,
        });
        _ = station.apply(Action::RemoveCrew {
            service,
            count: u64::MAX,
        });
    }
    for service in order {
        _ = station.apply(Action::AssignCrew {
            service,
            count: u64::MAX,
        });
    }
}

/// The same station with more Materials than it could spend, by way of an edited save.
fn with_endless_materials(station: &Station) -> Station {
    let mut save: serde_json::Value = serde_json::from_str(&station.save()).unwrap();
    save["station"]["materials"] = 1e15.into();
    Station::load(&save.to_string()).expect("only the Materials have changed")
}

pub(crate) fn operation(station: &Station, service: Service) -> Option<Operation> {
    operation_in(&station.view(), service).cloned()
}

/// The same when there is a view at hand, since making one takes far longer than reading it.
fn operation_in(view: &View, service: Service) -> Option<&Operation> {
    match &view.service(service)?.condition {
        ServiceCondition::Online(operation) => Some(operation),
        ServiceCondition::Offered | ServiceCondition::Waiting | ServiceCondition::ShutDown => None,
    }
}

pub(crate) fn next_upgrade(station: &Station, part: Part) -> Option<UpgradeView> {
    match part {
        Part::Reactor => Some(station.view().reactor.upgrade),
        Part::Service(service) => operation(station, service)?.upgrade,
    }
}

pub(crate) fn is_affordable(station: &Station, purchase: Purchase) -> bool {
    station.check(purchase.action()).is_ok()
}

impl Purchase {
    pub(crate) fn action(self) -> Action<'static> {
        match self {
            Self::Upgrade(part) => Action::Upgrade { part },
            Self::Stage => Action::StartStage,
        }
    }
}

/// Materials are the only cost for now. Anything else would have to be weighed against them.
pub(crate) fn price(cost: &[ResourceAmount]) -> f64 {
    cost.iter().map(|cost| cost.amount).sum()
}

fn level_of(view: &View, part: Part) -> u64 {
    match part {
        Part::Reactor => view.reactor.level,
        Part::Service(service) => {
            operation_in(view, service).map_or(0, |operation| operation.level)
        }
    }
}

pub(crate) fn levels(station: &Station) -> Levels {
    let view = station.view();
    PARTS.map(|part| level_of(&view, part))
}

fn online_count(station: &Station) -> usize {
    let view = station.view();
    SERVICES
        .into_iter()
        .filter(|&service| operation_in(&view, service).is_some())
        .count()
}

/// The crew that the services in `SERVICES` need to run fully, as far as they are online.
pub(crate) fn crew_needed(station: &Station) -> u64 {
    let view = station.view();
    SERVICES
        .into_iter()
        .filter(|&service| operation_in(&view, service).is_some())
        .filter_map(|service| Some(view.service(service)?.crew_needed))
        .sum()
}

/// Every service that keeps the station going is online and running fully. Construction doesn't
/// count, since the station is well without it.
pub(crate) fn is_thriving(station: &Station) -> bool {
    let view = station.view();
    SERVICES.into_iter().all(|service| {
        operation_in(&view, service).is_some_and(|operation| operation.efficiency >= 1.0)
    })
}
