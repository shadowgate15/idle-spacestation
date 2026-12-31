//! The people aboard, the room for them and where they work.

use std::time::Duration;

use crate::{
    action::Refusal,
    log::Event,
    service::{RunningService, Service},
    station::Station,
    tuning,
};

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
    /// When more crew are due, or `None` while there is no room for anyone.
    pub next_arrival: Option<Duration>,
    /// How many there is room for now, who would all arrive then.
    pub arriving: u64,
}

impl Station {
    pub(crate) fn assign_crew(&mut self, service: Service, count: u64) -> Result<(), Refusal> {
        self.check_placed_by_hand()?;
        let unassigned = self.unassigned_crew();
        let needed = self
            .running_service(service)
            .map_or(0, RunningService::crew_needed);
        let online = self.online_service_mut(service)?;
        let vacancies = needed.saturating_sub(online.crew);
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
        self.check_placed_by_hand()?;
        let online = self.online_service_mut(service)?;
        if online.crew == 0 {
            return Err(Refusal::NobodyAssigned);
        }
        online.crew = online.crew.saturating_sub(count);
        Ok(())
    }

    /// Has this many crew leave the station: the unassigned first, and then those at the services
    /// staffed last.
    pub(crate) fn lose_crew(&mut self, count: u64) {
        let leaving = count.min(self.headcount);
        let mut from_work = leaving.saturating_sub(self.unassigned_crew());
        for service in self.staffing_order().into_iter().rev() {
            if let Ok(online) = self.online_service_mut(service) {
                let taken = online.crew.min(from_work);
                online.crew -= taken;
                from_work -= taken;
            }
        }
        self.headcount -= leaving;
    }

    /// How well the crew of one service work, from 0 to 1.
    pub(crate) fn crew_effectiveness_at(&self, service: Service) -> f64 {
        match service {
            // Otherwise a lack of room would keep life support from making more.
            Service::LifeSupport => 1.0,
            Service::Fabrication | Service::Cooling | Service::Construction => {
                self.crew_effectiveness()
            }
        }
    }

    /// How many crew the station can support now.
    fn room(&self) -> f64 {
        self.life_support_room()
            .max(tuning::EMERGENCY_RESERVES_ROOM)
    }

    fn life_support_room(&self) -> f64 {
        whole_if_close(self.provided_by(Service::LifeSupport, tuning::life_support_room))
    }

    /// How well crew work outside life support, from 0 to 1.
    pub(crate) fn crew_effectiveness(&self) -> f64 {
        (self.room() / self.headcount as f64).min(1.0)
    }

    /// How many more crew there is room for.
    fn places_free(&self) -> u64 {
        // Converting to a whole number rounds down, as nobody arrives to part of a place.
        (self.room() as u64)
            .min(tuning::HIGHEST_COUNT)
            .saturating_sub(self.headcount)
    }

    /// Brings the next arrival nearer by one time step, and then everyone there is room for at
    /// once. The time doesn't pass while there is no room.
    pub(crate) fn receive_crew(&mut self) {
        let arriving = self.places_free();
        if arriving == 0 {
            return;
        }
        self.next_arrival_in = self.next_arrival_in.saturating_sub(tuning::TIME_STEP);
        if self.next_arrival_in.is_zero() {
            self.headcount += arriving;
            self.place_crew();
            self.log.record(Event::Arrived);
            // As when loading, what the hint is about isn't offered before it.
            self.hint_at_launching();
            self.offer_construction();
            self.next_arrival_in = tuning::ARRIVAL_INTERVAL;
        }
    }

    /// Whether online services need more crew than are aboard.
    pub(crate) fn is_short_of_crew(&self) -> bool {
        self.crew_needed() > self.headcount
    }

    /// The crew that all online services need to run fully.
    pub(crate) fn crew_needed(&self) -> u64 {
        self.running_services()
            .map(RunningService::crew_needed)
            .sum()
    }

    fn unassigned_crew(&self) -> u64 {
        let assigned: u64 = self.running_services().map(|running| running.crew).sum();
        self.headcount - assigned
    }

    pub(crate) fn crew_view(&self) -> CrewView {
        let arriving = self.places_free();
        CrewView {
            headcount: self.headcount,
            unassigned: self.unassigned_crew(),
            room: self.room(),
            on_reserves: self.life_support_room() < tuning::EMERGENCY_RESERVES_ROOM,
            effectiveness: self.crew_effectiveness(),
            next_arrival: (arriving > 0).then_some(self.next_arrival_in),
            arriving,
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
