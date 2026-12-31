//! What the station says about itself, in one or two short sentences.

use crate::{
    efficiency::{Cause, NeedsMet, Status},
    service::RunningService,
    station::Station,
    tuning,
};

/// A service that lacks something, with what holds it back.
struct HeldBack<'a> {
    running: RunningService<'a>,
    needs_met: NeedsMet,
    cause: Cause,
}

impl Station {
    /// Names the worst-off service and what holds it back. When there is none it says that all is
    /// well, or that the new station can be launched.
    pub(crate) fn headline(&self) -> String {
        if self.running_services().next().is_none() {
            return "I am awake. Fabrication is the only part I can reach.".to_string();
        }
        let Some(HeldBack {
            running,
            needs_met,
            cause,
        }) = self.worst_off_service()
        else {
            if self.is_ready_to_launch() {
                return "The new station is ready to launch. It only needs a name.".to_string();
            }
            return "Everything is where I left it.".to_string();
        };

        let name = running.service.name();
        let limit = running.power_limit.percent();
        let need = match cause {
            Cause::PowerLimit => {
                return format!("I am holding {name} back. My limit for it is {limit}%.")
            }
            Cause::PowerLimitAndRoom => {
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
            Cause::Room => "Its crew need room.",
            Cause::Crew => "It needs crew.",
            Cause::PowerAndRoom => "It needs power, and its crew need room.",
            Cause::PowerAndCrew => "It needs power and crew.",
        };
        match needs_met.status() {
            Status::BadlyShort => format!("I can barely feel {name}. {need}"),
            Status::Strained | Status::Healthy => format!("{name} aches. {need}"),
        }
    }

    /// The online service running least fully, or `None` when all have what they need. Of those
    /// about equally badly off it is the one offered first, so the headline doesn't flicker.
    fn worst_off_service(&self) -> Option<HeldBack<'_>> {
        self.running_services()
            .filter_map(|running| {
                let needs_met = self.needs_met(running);
                let cause = needs_met.cause()?;
                Some(HeldBack {
                    running,
                    needs_met,
                    cause,
                })
            })
            .reduce(|worst, next| {
                let gap = worst.needs_met.efficiency() - next.needs_met.efficiency();
                if gap > tuning::EQUALLY_SHORT_WITHIN {
                    next
                } else {
                    worst
                }
            })
    }
}
