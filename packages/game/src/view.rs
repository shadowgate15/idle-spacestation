//! Everything the player can know, gathered from each part of the station.

use crate::{
    automation::AutomationView,
    balance::BalanceView,
    construction::ConstructionView,
    crew::CrewView,
    materials::MaterialsView,
    power::PowerView,
    reactor::ReactorView,
    service::{Service, ServiceView},
    station::Station,
};

/// A snapshot of what the player can know about a station.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub name: String,
    /// What the station says about its biggest problem, in its own voice.
    pub headline: String,
    /// What has happened, in the station's own voice, newest first. No two lines are the same.
    pub log: Vec<String>,
    pub reactor: ReactorView,
    pub power: PowerView,
    pub crew: CrewView,
    pub materials: MaterialsView,
    /// `None` when no service that is online has work to do.
    pub balance: Option<BalanceView>,
    /// `None` until it is offered.
    pub automation: Option<AutomationView>,
    /// Where construction stands. `None` until it is offered. It is among the services too, for
    /// whatever treats every service alike.
    pub construction: Option<ConstructionView>,
    /// Only the services offered so far, in the order they are offered.
    pub services: Vec<ServiceView>,
}

impl View {
    /// The given service, or `None` if it hasn't been offered yet.
    pub fn service(&self, service: Service) -> Option<&ServiceView> {
        self.services.iter().find(|view| view.service == service)
    }
}

impl Station {
    pub fn view(&self) -> View {
        View {
            name: self.name.clone(),
            headline: self.headline(),
            log: self.log_lines(),
            reactor: self.reactor_view(),
            power: self.power_view(),
            crew: self.crew_view(),
            materials: self.materials_view(),
            balance: self.balance_view(),
            automation: self.automation_view(),
            construction: self.construction_view(),
            services: self.service_views(),
        }
    }
}
