//! Crew placement that the station does for the player, once they have bought it.

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal, log::Event, materials::ResourceAmount, service::Service, station::Station,
    tuning,
};

/// How far the player has come with automation. A save from before there was any holds none.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum Automation {
    #[default]
    NotOffered,
    Offered,
    Bought(CrewPlacement),
}

/// How the station places crew when it does so itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CrewPlacement {
    pub(crate) is_on: bool,
    /// Which service gets all the crew it needs first, then second and last.
    pub(crate) order: [Service; 3],
}

/// What the player can know about automation they have been offered.
#[derive(Clone, Debug, PartialEq)]
pub enum AutomationView {
    Offered {
        cost: Vec<ResourceAmount>,
        /// What the station still lacks of the cost. It is empty when automation is affordable.
        missing: Vec<ResourceAmount>,
        /// The order it starts with once bought.
        starting_order: [Service; 3],
    },
    Bought {
        is_on: bool,
        /// Every service that automation staffs, the one that gets crew first at the front.
        order: [Service; 3],
    },
}

impl Station {
    /// Offers automation once the station has been in full balance. Nothing takes the offer back.
    pub(crate) fn offer_automation(&mut self) {
        if matches!(self.automation, Automation::NotOffered)
            && self.log.contains(Event::FirstFullBalance)
        {
            self.automation = Automation::Offered;
            self.log.record(Event::AutomationOffered);
        }
    }

    pub(crate) fn buy_automation(&mut self) -> Result<(), Refusal> {
        match self.automation {
            Automation::NotOffered => return Err(Refusal::NotOffered),
            Automation::Bought(_) => return Err(Refusal::AlreadyBought),
            Automation::Offered => {}
        }
        self.spend(&tuning::automation_cost())?;
        self.automation = Automation::Bought(CrewPlacement {
            is_on: true,
            order: tuning::STARTING_ORDER,
        });
        self.log.record(Event::AutomationBought);
        Ok(())
    }

    pub(crate) fn switch_automation(&mut self, is_on: bool) -> Result<(), Refusal> {
        self.crew_placement_mut()?.is_on = is_on;
        Ok(())
    }

    pub(crate) fn staff_earlier(&mut self, service: Service) -> Result<(), Refusal> {
        let order = &mut self.crew_placement_mut()?.order;
        let place = place_in(order, service).ok_or(Refusal::NotOffered)?;
        let earlier = place.checked_sub(1).ok_or(Refusal::AlreadyFirst)?;
        order.swap(place, earlier);
        Ok(())
    }

    pub(crate) fn staff_later(&mut self, service: Service) -> Result<(), Refusal> {
        let order = &mut self.crew_placement_mut()?.order;
        let place = place_in(order, service).ok_or(Refusal::NotOffered)?;
        if place + 1 == order.len() {
            return Err(Refusal::AlreadyLast);
        }
        order.swap(place, place + 1);
        Ok(())
    }

    fn crew_placement_mut(&mut self) -> Result<&mut CrewPlacement, Refusal> {
        match &mut self.automation {
            Automation::NotOffered => Err(Refusal::NotOffered),
            Automation::Offered => Err(Refusal::NotBought),
            Automation::Bought(placement) => Ok(placement),
        }
    }

    /// Refuses while the station places the crew of this service itself.
    pub(crate) fn check_placed_by_hand(&self, service: Service) -> Result<(), Refusal> {
        if service == Service::Construction {
            return Ok(());
        }
        match self.automation {
            Automation::Bought(CrewPlacement { is_on: true, .. }) => {
                Err(Refusal::PlacedByAutomation)
            }
            _ => Ok(()),
        }
    }

    /// Gives each service in turn all the crew it needs, as far as there are crew. It changes
    /// nothing while automation is off, or when everyone is already where they should be. The crew of
    /// construction are the player's to place, so they stay there.
    pub(crate) fn place_crew(&mut self) {
        let Automation::Bought(CrewPlacement { is_on: true, order }) = self.automation else {
            return;
        };
        let mut unplaced = self.headcount - self.construction_crew();
        for service in order {
            if let Ok(online) = self.online_service_mut(service) {
                online.crew = tuning::crew_needed(service, online.level).min(unplaced);
                unplaced -= online.crew;
            }
        }
    }

    /// It is `None` until automation is offered.
    pub(crate) fn automation_view(&self) -> Option<AutomationView> {
        match &self.automation {
            Automation::NotOffered => None,
            Automation::Offered => {
                let cost = tuning::automation_cost();
                Some(AutomationView::Offered {
                    missing: self.missing(&cost),
                    cost,
                    starting_order: tuning::STARTING_ORDER,
                })
            }
            &Automation::Bought(CrewPlacement { is_on, order }) => {
                Some(AutomationView::Bought { is_on, order })
            }
        }
    }
}

/// `None` for construction, which automation doesn't staff.
fn place_in(order: &[Service; 3], service: Service) -> Option<usize> {
    order.iter().position(|&placed| placed == service)
}
