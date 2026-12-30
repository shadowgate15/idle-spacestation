//! The Materials stockpile, what fabrication adds to it and what is spent from it.

use crate::{action::Refusal, service::Service, station::Station, tuning};

/// Something a station stockpiles and spends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Resource {
    Materials,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResourceAmount {
    pub resource: Resource,
    pub amount: f64,
}

/// What the player can know about Materials.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialsView {
    pub stock: f64,
    /// Materials made each second.
    pub rate: f64,
}

impl Station {
    pub(crate) fn materials_view(&self) -> MaterialsView {
        MaterialsView {
            stock: self.materials,
            rate: self.materials_rate(),
        }
    }

    /// Adds what fabrication makes in one time step.
    pub(crate) fn make_materials(&mut self) {
        self.materials += self.materials_rate() * tuning::TIME_STEP.as_secs_f64();
    }

    /// Pays a whole cost, or takes nothing when any of it is lacking.
    pub(crate) fn spend(&mut self, cost: &[ResourceAmount]) -> Result<(), Refusal> {
        if !self.missing(cost).is_empty() {
            return Err(Refusal::Unaffordable);
        }
        for &ResourceAmount { resource, amount } in cost {
            match resource {
                Resource::Materials => self.materials -= amount,
            }
        }
        Ok(())
    }

    /// How much more of each resource it takes to pay a cost, leaving out what there is enough of.
    pub(crate) fn missing(&self, cost: &[ResourceAmount]) -> Vec<ResourceAmount> {
        cost.iter()
            .filter_map(|&ResourceAmount { resource, amount }| {
                let stock = match resource {
                    Resource::Materials => self.materials,
                };
                (stock < amount).then_some(ResourceAmount {
                    resource,
                    amount: amount - stock,
                })
            })
            .collect()
    }

    fn materials_rate(&self) -> f64 {
        self.online_service(Service::Fabrication)
            .map_or(0.0, |online| {
                tuning::fabrication_rate(online.level)
                    * self.needs_met(Service::Fabrication, online).efficiency()
            })
    }
}
