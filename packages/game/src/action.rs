//! What the player can do, and why it may not be allowed.

use std::{error::Error, fmt};

use crate::{
    follow_up::Happening, power::PowerLimit, service::Service, station::Station, tuning,
    upgrade::Part,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action<'a> {
    BringOnline {
        service: Service,
    },
    /// Assigns up to `count` unassigned crew, stopping at what the service needs.
    AssignCrew {
        service: Service,
        count: u64,
    },
    /// Removes up to `count` crew, who become unassigned.
    RemoveCrew {
        service: Service,
        count: u64,
    },
    /// Sets the most power an online service may draw.
    LimitPower {
        service: Service,
        limit: PowerLimit,
    },
    /// Raises the reactor or an online service by one level.
    Upgrade {
        part: Part,
    },
    /// Pays for the station to place the crew itself, and switches that on.
    BuyAutomation,
    /// Starts or stops the station placing the crew. Stopping leaves everyone where they are.
    SwitchAutomation {
        is_on: bool,
    },
    /// Moves a service one place up the order that automation gives services crew in.
    StaffEarlier {
        service: Service,
    },
    /// Moves a service one place down the order that automation gives services crew in.
    StaffLater {
        service: Service,
    },
    /// Pays for the next stage of the new station, which construction then works on.
    StartStage,
    /// Sends the finished new station on its way under this name, ignoring any space around it. Two
    /// crew leave with it, and construction shuts down for good.
    Launch {
        name: &'a str,
    },
    /// Gives the station another name, ignoring any space around it.
    Rename {
        name: &'a str,
    },
}

/// Why an action isn't allowed. Displays as a sentence for the player, to be shown
/// beside the part the action was for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotOffered,
    AlreadyOnline,
    NotOnline,
    FullyStaffed,
    NobodyUnassigned,
    NobodyAssigned,
    Unaffordable,
    NotBought,
    AlreadyBought,
    PlacedByAutomation,
    AlreadyFirst,
    AlreadyLast,
    HighestLevel,
    NotUpgradable,
    StageUnderWay,
    NoStageLeft,
    NotBuilt,
    AlreadyLaunched,
    NameBlank,
    NameTooLong,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::NotOffered => "It can't be reached yet.",
            Refusal::AlreadyOnline => "It is already online.",
            Refusal::NotOnline => "It is offline.",
            Refusal::FullyStaffed => "It has all the crew it needs.",
            Refusal::NobodyUnassigned => "There are no unassigned crew.",
            Refusal::NobodyAssigned => "It has no crew to remove.",
            Refusal::Unaffordable => "It costs more than there is.",
            Refusal::NotBought => "It hasn't been bought yet.",
            Refusal::AlreadyBought => "It has already been bought.",
            Refusal::PlacedByAutomation => "Its crew are placed by automation.",
            Refusal::AlreadyFirst => "It is already first.",
            Refusal::AlreadyLast => "It is already last.",
            Refusal::HighestLevel => "It can't go any higher.",
            Refusal::NotUpgradable => "It can't be upgraded.",
            Refusal::StageUnderWay => "A stage is already under way.",
            Refusal::NoStageLeft => "There is no stage left to build.",
            Refusal::NotBuilt => "The new station isn't finished yet.",
            Refusal::AlreadyLaunched => "The new station has already launched.",
            Refusal::NameBlank => "It can't be blank.",
            Refusal::NameTooLong => {
                return write!(
                    f,
                    "It can't be longer than {} characters.",
                    tuning::LONGEST_NAME
                )
            }
        })
    }
}

impl Error for Refusal {}

impl Station {
    /// Carries out an action, or changes nothing and says why it isn't allowed.
    pub fn apply(&mut self, action: Action) -> Result<(), Refusal> {
        match action {
            Action::BringOnline { service } => self.bring_online(service),
            Action::AssignCrew { service, count } => self.assign_crew(service, count),
            Action::RemoveCrew { service, count } => self.remove_crew(service, count),
            Action::LimitPower { service, limit } => self.limit_power(service, limit),
            Action::Upgrade { part } => self.upgrade(part),
            Action::BuyAutomation => self.buy_automation(),
            Action::SwitchAutomation { is_on } => self.switch_automation(is_on),
            Action::StaffEarlier { service } => self.staff_earlier(service),
            Action::StaffLater { service } => self.staff_later(service),
            Action::StartStage => self.start_stage(),
            Action::Launch { name } => self.launch(name),
            Action::Rename { name } => self.rename(name),
        }?;
        self.follow_up(Happening::PlayerActed);
        Ok(())
    }

    /// Whether an action is allowed now, without carrying it out.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.clone().apply(action)
    }
}
