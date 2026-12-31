//! Crew placement that the station does for the player, once they have bought it.

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    log::Event,
    materials::ResourceAmount,
    service::{RunningService, Service},
    station::Station,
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
    /// Every online service, the one that gets all the crew it needs first at the front.
    pub(crate) order: Vec<Service>,
}

/// What the player can know about automation they have been offered.
#[derive(Clone, Debug, PartialEq)]
pub enum AutomationView {
    Offered {
        cost: Vec<ResourceAmount>,
        /// What the station still lacks of the cost. It is empty when automation is affordable.
        missing: Vec<ResourceAmount>,
        /// The order it starts with once bought.
        starting_order: Vec<Service>,
    },
    Bought {
        is_on: bool,
        /// Every service that automation staffs, the one that gets crew first at the front.
        order: Vec<Service>,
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
            order: self.starting_order(),
        });
        self.log.record(Event::AutomationBought);
        Ok(())
    }

    pub(crate) fn switch_automation(&mut self, is_on: bool) -> Result<(), Refusal> {
        self.crew_placement_mut()?.is_on = is_on;
        Ok(())
    }

    pub(crate) fn staff_earlier(&mut self, service: Service) -> Result<(), Refusal> {
        let (order, place) = self.place_in_order_mut(service)?;
        let earlier = place.checked_sub(1).ok_or(Refusal::AlreadyFirst)?;
        order.swap(place, earlier);
        Ok(())
    }

    pub(crate) fn staff_later(&mut self, service: Service) -> Result<(), Refusal> {
        let (order, place) = self.place_in_order_mut(service)?;
        if place + 1 == order.len() {
            return Err(Refusal::AlreadyLast);
        }
        order.swap(place, place + 1);
        Ok(())
    }

    /// The order, and where in it a service comes.
    fn place_in_order_mut(
        &mut self,
        service: Service,
    ) -> Result<(&mut Vec<Service>, usize), Refusal> {
        let refusal = if self.services.contains_key(&service) {
            Refusal::NotOnline
        } else {
            Refusal::NotOffered
        };
        let order = &mut self.crew_placement_mut()?.order;
        let place = order.iter().position(|&placed| placed == service);
        Ok((order, place.ok_or(refusal)?))
    }

    /// The order for a new purchase, with construction last once it is online.
    fn starting_order(&self) -> Vec<Service> {
        let mut order = tuning::STARTING_ORDER.to_vec();
        if self.is_online(Service::Construction) {
            order.push(Service::Construction);
        }
        order
    }

    /// Puts a service that is online last in the order, unless it already has a place there.
    pub(crate) fn add_to_order(&mut self, service: Service) {
        if let Automation::Bought(CrewPlacement { order, .. }) = &mut self.automation {
            if !order.contains(&service) {
                order.push(service);
            }
        }
    }

    /// Takes a service that has shut down out of the order.
    pub(crate) fn remove_from_order(&mut self, service: Service) {
        if let Automation::Bought(CrewPlacement { order, .. }) = &mut self.automation {
            order.retain(|&placed| placed != service);
        }
    }

    /// The order that services get crew in, or would if automation were on or bought.
    pub(crate) fn staffing_order(&self) -> Vec<Service> {
        match &self.automation {
            Automation::Bought(CrewPlacement { order, .. }) => order.clone(),
            Automation::NotOffered | Automation::Offered => self.starting_order(),
        }
    }

    fn crew_placement_mut(&mut self) -> Result<&mut CrewPlacement, Refusal> {
        match &mut self.automation {
            Automation::NotOffered => Err(Refusal::NotOffered),
            Automation::Offered => Err(Refusal::NotBought),
            Automation::Bought(placement) => Ok(placement),
        }
    }

    /// Refuses while the station places the crew itself.
    pub(crate) fn check_placed_by_hand(&self) -> Result<(), Refusal> {
        match self.automation {
            Automation::Bought(CrewPlacement { is_on: true, .. }) => {
                Err(Refusal::PlacedByAutomation)
            }
            _ => Ok(()),
        }
    }

    /// Gives each service in turn all the crew it needs, as far as there are crew, and skips those
    /// with no work to do. It changes nothing while automation is off, or when everyone is already
    /// where they should be.
    pub(crate) fn place_crew(&mut self) {
        let Automation::Bought(CrewPlacement { is_on: true, order }) = &self.automation else {
            return;
        };
        let mut unplaced = self.headcount;
        for service in order.clone() {
            let needed = self
                .running_service(service)
                .map_or(0, RunningService::crew_needed);
            if let Ok(online) = self.online_service_mut(service) {
                online.crew = needed.min(unplaced);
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
                    starting_order: self.starting_order(),
                })
            }
            Automation::Bought(CrewPlacement { is_on, order }) => Some(AutomationView::Bought {
                is_on: *is_on,
                order: order.clone(),
            }),
        }
    }
}
