//! What the station says about itself, in one or two short sentences.

use crate::{
    efficiency::{Cause, NeedsMet, Status},
    service::{OnlineService, Service},
    station::Station,
    tuning,
};

impl Station {
    /// Names the worst-off service and what holds it back, or says that all is well.
    pub(crate) fn headline(&self) -> String {
        if self.online_services().next().is_none() {
            return "I am awake. Fabrication is the only part I can reach.".to_string();
        }
        let Some((service, online, needs_met, cause)) = self.worst_off_service() else {
            return "Everything is where I left it.".to_string();
        };

        let name = service.name();
        // A service with all the crew it needs is only short of them because they are crowded.
        let is_crowded = online.crew >= tuning::crew_needed(service, online.level);
        let limit = online.power_limit.percent();
        let need = match cause {
            Cause::PowerLimit => {
                return format!("I am holding {name} back. My limit for it is {limit}%.")
            }
            Cause::PowerLimitAndCrew if is_crowded => {
                return format!(
                    "I am holding {name} back with a {limit}% limit. Its crew also need room."
                )
            }
            Cause::PowerLimitAndCrew => {
                return format!(
                    "I am holding {name} back with a {limit}% limit. It also needs crew."
                )
            }
            Cause::Power => "It needs power.",
            Cause::Crew if is_crowded => "Its crew need room.",
            Cause::Crew => "It needs crew.",
            Cause::PowerAndCrew if is_crowded => "It needs power, and its crew need room.",
            Cause::PowerAndCrew => "It needs power and crew.",
        };
        match needs_met.status() {
            Status::BadlyShort => format!("I can barely feel {name}. {need}"),
            Status::Strained | Status::Healthy => format!("{name} aches. {need}"),
        }
    }

    /// The online service running least fully, or `None` when all have what they need. Of those
    /// about equally badly off it is the one offered first, so the headline doesn't flicker.
    fn worst_off_service(&self) -> Option<(Service, &OnlineService, NeedsMet, Cause)> {
        self.online_services()
            .filter_map(|(service, online)| {
                let needs_met = self.needs_met(service, online);
                let cause = needs_met.cause()?;
                Some((service, online, needs_met, cause))
            })
            .reduce(|worst, next| {
                let gap = worst.2.efficiency() - next.2.efficiency();
                if gap > tuning::EQUALLY_SHORT_WITHIN {
                    next
                } else {
                    worst
                }
            })
    }
}
