//! How well the whole station is doing. It is information only: no rule may depend on it.

use crate::{efficiency::Status, station::Station};

/// What the player can know about the station's balance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceView {
    /// The average efficiency of the online services with work to do, from 0 to 1.
    pub level: f64,
    pub status: Status,
}

impl Station {
    /// It is `None` when no service that is online has work to do.
    pub(crate) fn balance_view(&self) -> Option<BalanceView> {
        let efficiencies: Vec<f64> = self
            .running_services()
            .map(|running| self.needs_met(running).efficiency())
            .collect();
        if efficiencies.is_empty() {
            return None;
        }
        let level = efficiencies.iter().sum::<f64>() / efficiencies.len() as f64;
        Some(BalanceView {
            level,
            status: Status::at(level),
        })
    }
}
