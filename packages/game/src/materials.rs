//! The Materials stockpile and what fabrication adds to it.

use crate::{service::Service, station::Station, tuning};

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

    fn materials_rate(&self) -> f64 {
        tuning::FABRICATION_RATE * self.efficiency(Service::Fabrication)
    }
}
