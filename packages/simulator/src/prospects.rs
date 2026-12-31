//! What each upgrade would lead to, as a careful player could work out from the screen.
//!
//! It is found by trying the upgrade on a copy of the station, so it keeps up with the rules.

use std::{collections::HashMap, time::Duration};

use game::{
    Action, Operation, Part, PowerLimit, ReactorCooling, ResourceAmount, Service, ServiceCondition,
    Station, UpgradeView,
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
}

/// Remembers what it has worked out, since it depends on little but the levels.
#[derive(Default)]
pub struct Prospects {
    settled: HashMap<(Levels, Levels), Settled>,
    costs: HashMap<(Part, u64), f64>,
    outlooks: HashMap<Levels, Outlook>,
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
        let making_way = self.making_way_for_fabrication(station, levels);
        if let Some(plan) = making_way {
            let gain = self.rate(station, plan) - rate;
            if gain > rate * WORTHWHILE_GAIN {
                plans.push((plan, gain));
            }
        }

        // Fabrication waits for whatever makes way for it, unless it is worth buying anyway.
        let next_in = |plan: Levels| -> Vec<Part> {
            let planned = || PARTS.into_iter().zip(plan).filter(|&(_, count)| count > 0);
            let is_making_way = planned().count() > 1;
            planned()
                .map(|(part, _)| part)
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
            .map(|index| next_in(plans[index].0));

        let making_way = making_way.map(next_in);
        let best = best
            .or_else(|| making_way.clone())
            .unwrap_or_else(|| vec![FABRICATION]);
        Outlook {
            sensible: PARTS
                .into_iter()
                .filter(|part| plans.iter().any(|&(plan, _)| next_in(plan).contains(part)))
                .collect(),
            bottleneck: making_way.as_ref().unwrap_or(&best)[0],
            best,
        }
    }

    /// Cheap upgrades that end with one of fabrication's running fully, or `None` when it would
    /// take too many.
    fn making_way_for_fabrication(&mut self, station: &Station, levels: Levels) -> Option<Levels> {
        // More power can come from either, and which is cheaper depends on what both would need.
        [Part::Service(Service::Cooling), Part::Reactor]
            .into_iter()
            .filter_map(|preferred| {
                let plan = self.making_way_with(station, preferred)?;
                Some((self.cost(station, levels, plan), plan))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, plan)| plan)
    }

    /// Adds whatever the station would be short of until nothing is, then leaves out what turned
    /// out not to be needed.
    fn making_way_with(&mut self, station: &Station, preferred: Part) -> Option<Levels> {
        let index_of = |part| PARTS.iter().position(|&one| one == part).unwrap();
        let mut plan = [0; 4];
        plan[index_of(FABRICATION)] = 1;
        for _ in 0..=MOST_MAKING_WAY {
            let settled = self.settled(station, plan);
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
                while plan[index] > 0 {
                    let mut fewer = plan;
                    fewer[index] -= 1;
                    if !self.settled(station, fewer).is_thriving {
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
                    while level_of(&tried, part) < level {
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
        let settled = self.settled(station, plan);
        *settled
            .rate
            .get_or_insert_with(|| best_rate(&settled.station, settled.is_thriving))
    }

    fn settled(&mut self, station: &Station, plan: Levels) -> &mut Settled {
        self.settled
            .entry((levels(station), plan))
            .or_insert_with(|| {
                let mut tried = with_endless_materials(station);
                for (part, count) in PARTS.into_iter().zip(plan) {
                    for _ in 0..count {
                        // A service that isn't online has no upgrade to try.
                        _ = tried.apply(Action::Upgrade { part });
                    }
                }
                settle_at_best(tried)
            })
    }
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

/// Also lifts every power limit, since one that suits where crew are now would hide what moving them
/// can do, and stops automation from putting them back.
fn place_all(station: &mut Station, order: [Service; 3]) {
    // Refused until automation is bought.
    _ = station.apply(Action::SwitchAutomation { is_on: false });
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
    match &station.view().service(service)?.condition {
        ServiceCondition::Online(operation) => Some(operation.clone()),
        ServiceCondition::Offered | ServiceCondition::Waiting | ServiceCondition::ShutDown => None,
    }
}

pub(crate) fn next_upgrade(station: &Station, part: Part) -> Option<UpgradeView> {
    match part {
        Part::Reactor => Some(station.view().reactor.upgrade),
        Part::Service(service) => operation(station, service)?.upgrade,
    }
}

pub(crate) fn is_affordable(station: &Station, part: Part) -> bool {
    station.check(Action::Upgrade { part }).is_ok()
}

/// Materials are the only cost for now. Anything else would have to be weighed against them.
pub(crate) fn price(cost: &[ResourceAmount]) -> f64 {
    cost.iter().map(|cost| cost.amount).sum()
}

fn level_of(station: &Station, part: Part) -> u64 {
    match part {
        Part::Reactor => station.view().reactor.level,
        Part::Service(service) => {
            operation(station, service).map_or(0, |operation| operation.level)
        }
    }
}

pub(crate) fn levels(station: &Station) -> Levels {
    PARTS.map(|part| level_of(station, part))
}

fn online_count(station: &Station) -> usize {
    SERVICES
        .into_iter()
        .filter(|&service| operation(station, service).is_some())
        .count()
}

/// The crew that every online service needs to run fully.
pub(crate) fn crew_needed(station: &Station) -> u64 {
    let services = station.view().services;
    let online = |view: &&game::ServiceView| matches!(view.condition, ServiceCondition::Online(_));
    services
        .iter()
        .filter(online)
        .map(|view| view.crew_needed)
        .sum()
}

/// Every service is online and running fully.
pub(crate) fn is_thriving(station: &Station) -> bool {
    online_count(station) == SERVICES.len()
        && station
            .view()
            .balance
            .is_some_and(|balance| balance.level >= 1.0)
}
