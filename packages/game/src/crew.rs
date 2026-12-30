//! The people aboard, the room for them and where they work.

use std::time::Duration;

use crate::{action::Refusal, log::Event, service::Service, station::Station, tuning};

/// What the player can know about the crew.
#[derive(Clone, Debug, PartialEq)]
pub struct CrewView {
    pub headcount: u64,
    pub unassigned: u64,
    /// How many crew the station can support now. The last one may be supported only in part.
    pub room: f64,
    /// Whether that room comes from emergency reserves rather than life support.
    pub on_reserves: bool,
    /// How well crew work, from 0 to 1. It is below 1 when there are more of them than there is
    /// room for. Life support's own crew always work fully.
    pub effectiveness: f64,
    /// When the next crew member is due, or `None` while there is no room for one.
    pub next_arrival: Option<Duration>,
}

impl Station {
    pub(crate) fn assign_crew(&mut self, service: Service, count: u64) -> Result<(), Refusal> {
        let unassigned = self.unassigned_crew();
        let online = self.online_service_mut(service)?;
        let vacancies = tuning::crew_needed(service, online.level).saturating_sub(online.crew);
        if vacancies == 0 {
            return Err(Refusal::FullyStaffed);
        }
        if unassigned == 0 {
            return Err(Refusal::NobodyUnassigned);
        }
        online.crew += count.min(vacancies).min(unassigned);
        Ok(())
    }

    pub(crate) fn remove_crew(&mut self, service: Service, count: u64) -> Result<(), Refusal> {
        let online = self.online_service_mut(service)?;
        if online.crew == 0 {
            return Err(Refusal::NobodyAssigned);
        }
        online.crew = online.crew.saturating_sub(count);
        Ok(())
    }

    /// How well the crew of one service work, from 0 to 1.
    pub(crate) fn crew_effectiveness_at(&self, service: Service) -> f64 {
        match service {
            // Otherwise a lack of room would keep life support from making more.
            Service::LifeSupport => 1.0,
            Service::Fabrication | Service::Cooling => self.crew_effectiveness(),
        }
    }

    /// How many crew the station can support now.
    fn room(&self) -> f64 {
        self.life_support_room()
            .max(tuning::EMERGENCY_RESERVES_ROOM)
    }

    fn life_support_room(&self) -> f64 {
        self.online_service(Service::LifeSupport)
            .map_or(0.0, |online| {
                let room = tuning::life_support_room(online.level)
                    * self.needs_met(Service::LifeSupport, online).efficiency();
                whole_if_close(room)
            })
    }

    /// How well crew work outside life support, from 0 to 1.
    pub(crate) fn crew_effectiveness(&self) -> f64 {
        (self.room() / self.headcount as f64).min(1.0)
    }

    fn has_room_for_another(&self) -> bool {
        self.headcount < tuning::HIGHEST_COUNT && (self.headcount + 1) as f64 <= self.room()
    }

    /// Brings the next crew member nearer by one time step. They wait while there is no room.
    pub(crate) fn receive_crew(&mut self) {
        if !self.has_room_for_another() {
            return;
        }
        self.next_arrival_in = self.next_arrival_in.saturating_sub(tuning::TIME_STEP);
        if self.next_arrival_in.is_zero() {
            self.headcount += 1;
            self.log.record(Event::Arrived);
            self.next_arrival_in = tuning::ARRIVAL_INTERVAL;
        }
    }

    /// Whether online services need more crew than are aboard.
    pub(crate) fn is_short_of_crew(&self) -> bool {
        self.crew_needed() > self.headcount
    }

    /// The crew that all online services need to run fully.
    pub(crate) fn crew_needed(&self) -> u64 {
        self.online_services()
            .map(|(service, online)| tuning::crew_needed(service, online.level))
            .sum()
    }

    fn unassigned_crew(&self) -> u64 {
        let assigned: u64 = self.online_services().map(|(_, online)| online.crew).sum();
        self.headcount - assigned
    }

    pub(crate) fn crew_view(&self) -> CrewView {
        CrewView {
            headcount: self.headcount,
            unassigned: self.unassigned_crew(),
            room: self.room(),
            on_reserves: self.life_support_room() < tuning::EMERGENCY_RESERVES_ROOM,
            effectiveness: self.crew_effectiveness(),
            next_arrival: self.has_room_for_another().then_some(self.next_arrival_in),
        }
    }
}

/// Multiplying fractions can leave a whole number a hair short, which would cost a place.
fn whole_if_close(room: f64) -> f64 {
    const TOLERANCE: f64 = 1e-9;

    let whole = room.round();
    if (room - whole).abs() <= whole * TOLERANCE {
        whole
    } else {
        room
    }
}
