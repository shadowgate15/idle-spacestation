//! The people aboard and where they work.

use crate::{
    action::Refusal,
    service::{OnlineService, Service},
    station::Station,
    tuning,
};

/// What the player can know about the crew.
#[derive(Clone, Debug, PartialEq)]
pub struct CrewView {
    pub headcount: u64,
    pub unassigned: u64,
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

    /// How much of an online service's need for crew is met, from 0 to 1.
    pub(crate) fn crew_met(&self, service: Service, online: &OnlineService) -> f64 {
        online.crew as f64 / tuning::crew_needed(service, online.level) as f64
    }

    fn unassigned_crew(&self) -> u64 {
        let assigned: u64 = self.online_services().map(|(_, online)| online.crew).sum();
        self.headcount - assigned
    }

    pub(crate) fn crew_view(&self) -> CrewView {
        CrewView {
            headcount: self.headcount,
            unassigned: self.unassigned_crew(),
        }
    }
}
