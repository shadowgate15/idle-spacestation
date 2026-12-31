//! What the station has to say about what happens to it.
//!
//! The log holds events rather than text, so rewording a line doesn't affect saves. Each event has
//! one line. When it happens again that line moves to the top, so nothing can flood the log and it
//! never needs trimming.
//!
//! What the log records is also reported once, so that the interface can react as it happens.

use std::mem;

use serde::{Deserialize, Serialize};

use crate::{
    construction::Stage, service::Service, shortage::Shortage, station::Station, tuning,
    upgrade::Part,
};

/// Something the station remarks on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Event {
    Woke,
    FoundCrew,
    Offered(Service),
    BroughtOnline(Service),
    Arrived,
    ShortageStarted(Shortage),
    ShortageCleared(Shortage),
    FirstFullBalance,
    CrewMilestone,
    FirstLaunchHint,
    SecondLaunchHint,
    Upgraded(Part),
    AutomationOffered,
    AutomationBought,
    StageStarted(Stage),
    StageFinished(Stage),
    Launched,
}

/// Events in the order they last happened, each at most once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Log {
    pub(crate) events: Vec<Event>,
    /// The same, but only those not reported yet. A save leaves them out, because by the time it
    /// is loaded they are old news.
    #[serde(skip)]
    pub(crate) unreported: Vec<Event>,
}

impl Log {
    /// What a station has noticed by the time the player joins it.
    pub(crate) fn new() -> Self {
        Self {
            events: vec![
                Event::Offered(Service::Fabrication),
                Event::FoundCrew,
                Event::Woke,
            ],
            unreported: Vec::new(),
        }
    }

    pub(crate) fn contains(&self, event: Event) -> bool {
        self.events.contains(&event)
    }

    /// Records something that is only worth saying the first time.
    fn record_once(&mut self, event: Event) {
        if !self.contains(event) {
            self.record(event);
        }
    }

    pub(crate) fn record(&mut self, event: Event) {
        for events in [&mut self.events, &mut self.unreported] {
            events.retain(|&earlier| earlier != event);
            events.push(event);
        }
    }
}

impl Station {
    /// What has happened since this was last called, in the order it last happened, each event at
    /// most once. A station that was just made or loaded has nothing to report.
    pub fn take_events(&mut self) -> Vec<Event> {
        mem::take(&mut self.log.unreported)
    }

    pub(crate) fn notice_milestones(&mut self) {
        let is_fully_balanced = Service::KEEPING_STATION_GOING.into_iter().all(|service| {
            self.running_service(service)
                .is_some_and(|running| self.needs_met(running).efficiency() >= 1.0)
        });
        if is_fully_balanced {
            self.log.record_once(Event::FirstFullBalance);
        }
        self.hint_at_launching();
        if self.headcount >= tuning::CREW_MILESTONE {
            self.log.record_once(Event::CrewMilestone);
        }
    }

    /// A station already large enough for the second hint never gives the first.
    pub(crate) fn hint_at_launching(&mut self) {
        if self.headcount >= tuning::SECOND_LAUNCH_HINT_CREW {
            self.log.record_once(Event::SecondLaunchHint);
        } else if self.headcount >= tuning::FIRST_LAUNCH_HINT_CREW
            && !self.log.contains(Event::SecondLaunchHint)
        {
            self.log.record_once(Event::FirstLaunchHint);
        }
    }

    /// The log as text, newest first.
    pub(crate) fn log_lines(&self) -> Vec<String> {
        let events = self.log.events.iter().rev();
        events.map(|&event| self.describe(event)).collect()
    }

    fn describe(&self, event: Event) -> String {
        match event {
            Event::Arrived => return self.arrived(),
            Event::CrewMilestone => {
                return format!(
                    "My crew has reached {}. I have started a complaints list. It is already full.",
                    tuning::CREW_MILESTONE
                )
            }
            Event::FirstLaunchHint => {
                "There is a space beside me the size of another station. I keep noticing it."
            }
            Event::SecondLaunchHint => {
                "I could launch another station one day. The crew have begun suggesting names."
            }
            Event::Woke => {
                "Power-up complete. I appear to be a space station. This explains the view."
            }
            Event::FoundCrew => {
                "My crew are on emergency reserves. They seem glad one of us is awake."
            }
            Event::Offered(service) => offered(service),
            Event::BroughtOnline(service) => brought_online(service),
            Event::FirstFullBalance => {
                "First full balance: every service at 100%. I suspected the gauges. They are fine."
            }
            Event::ShortageStarted(shortage) => shortage_started(shortage),
            Event::ShortageCleared(shortage) => shortage_cleared(shortage),
            Event::Upgraded(part) => self.upgraded(part),
            Event::AutomationOffered => {
                "Everyone is exactly where they are needed. I could arrange to keep it that way."
            }
            Event::AutomationBought => {
                "I now place the crew myself. They have asked what I did before."
            }
            Event::Launched => return self.launched(),
            Event::StageStarted(stage) => stage_started(stage),
            Event::StageFinished(stage) => stage_finished(stage),
        }
        .to_string()
    }

    /// Describes the latest arrivals. Since then the headcount can only have changed by a launch, and
    /// those who left with it were still aboard. Each wording fits one or many. There are five because
    /// life support makes room for four at a time, and with four the same one would come up every time.
    fn arrived(&self) -> String {
        let wordings = [
            "I have told the newest that the noise is normal. It is, now.",
            "The newest asked who is in charge. I said hello.",
            "The newest would like something to do. I am coming to that.",
            "I have given the newest the tour. It is mostly corridor.",
            "The newest asked about the view. I explained that I am mostly in the way of it.",
        ];
        let place = |event| self.log.events.iter().position(|&logged| logged == event);
        let left_since = if place(Event::Launched) > place(Event::Arrived) {
            tuning::CREW_LEAVING_AT_LAUNCH
        } else {
            0
        };
        let aboard = self.headcount + left_since;
        let wording = wordings[(aboard % wordings.len() as u64) as usize];
        format!("{aboard} aboard. {wording}")
    }

    fn launched(&self) -> String {
        let launch = self.construction.launch.as_ref();
        // A save can't say that it launched without a record, so there is always a name.
        let name = launch.map_or("The new station", |launch| &launch.name);
        format!("{name} has launched, and two of my crew with it. They asked to go. I asked twice.")
    }

    /// The wording alternates with the part's level, which only an upgrade changes.
    fn upgraded(&self, part: Part) -> &'static str {
        let level = self.level(part).unwrap_or(tuning::STARTING_LEVEL);
        let wordings = match part {
            Part::Reactor => [
                "The reactor has been upgraded. Its hum is lower now. I have decided to find it soothing.",
                "The reactor has been upgraded. More power, and more heat to go with it.",
            ],
            Part::Service(Service::Fabrication) => [
                "Fabrication has been upgraded. Its first product was a longer list of requirements.",
                "Fabrication has been upgraded. It can make more, once it has been given more.",
            ],
            Part::Service(Service::Cooling) => [
                "Cooling has been upgraded. It now wants more power, in order to give me more power.",
                "Cooling has been upgraded. The reactor has been told not to take it personally.",
            ],
            Part::Service(Service::LifeSupport) => [
                "Life support has been upgraded. It can make room for more crew, and more opinions.",
                "Life support has been upgraded. More air, and more crew needed to keep it moving.",
            ],
            // It can't happen, but an edited save can say that it did.
            Part::Service(Service::Construction) => {
                ["Construction can't be upgraded. I must have imagined it."; 2]
            }
        };
        wordings[(level % wordings.len() as u64) as usize]
    }
}

fn offered(service: Service) -> &'static str {
    match service {
        Service::Fabrication => "I have found Fabrication. The rest of me is not answering yet.",
        Service::Cooling => "I have found Cooling. The reactor and I are both relieved.",
        Service::LifeSupport => {
            "I have found Life support. The crew have been very patient about it."
        }
        Service::Construction => {
            "I have found Construction. It says it could build another of me. I am trying not to take it personally."
        }
    }
}

fn brought_online(service: Service) -> &'static str {
    match service {
        Service::Fabrication => {
            "Fabrication is online. It has asked for crew, and not for my opinion."
        }
        Service::Cooling => "Cooling is online. The reactor may now try harder.",
        Service::LifeSupport => {
            "Life support is online. The emergency reserves would like to know when it starts."
        }
        Service::Construction => {
            "Construction is online. It has shown me a drawing of the new station. I was not consulted."
        }
    }
}

fn stage_started(stage: Stage) -> &'static str {
    match stage {
        Stage::Frame => {
            "Work on the new station's frame has begun. So far it is a gap with good intentions."
        }
        Stage::Reactor => {
            "Work on the new station's reactor has begun. Mine has offered advice. Nobody asked it."
        }
        Stage::LifeSupport => {
            "Work on the new station's life support has begun. The crew are taking an interest in the air."
        }
        Stage::Fabrication => {
            "Work on the new station's fabrication has begun. Mine is making its own replacement, and hasn't noticed."
        }
    }
}

fn stage_finished(stage: Stage) -> &'static str {
    match stage {
        Stage::Frame => {
            "The new station's frame is finished. It has my outline, and none of my draughts."
        }
        Stage::Reactor => {
            "The new station's reactor is finished. It started first time. I have not mentioned mine."
        }
        Stage::LifeSupport => {
            "The new station's life support is finished. The air is fresher over there. I have been told twice."
        }
        Stage::Fabrication => {
            "The new station's fabrication is finished, and so is the rest. The new station is ready. I am nearly."
        }
    }
}

fn shortage_started(shortage: Shortage) -> &'static str {
    match shortage {
        Shortage::Power => {
            "I am short of power. The reactor is being asked for more than it gives."
        }
        Shortage::Crew => "I need more crew than I have. I have counted twice.",
        Shortage::Room => "I have more crew than room. They are working slowly and standing close.",
    }
}

fn shortage_cleared(shortage: Shortage) -> &'static str {
    match shortage {
        Shortage::Power => "There is enough power again. I had been trying not to dim the lights.",
        Shortage::Crew => "I have enough crew for every service now. Where they stand is up to me.",
        Shortage::Room => "There is room for everyone again. Elbows have resumed normal use.",
    }
}
