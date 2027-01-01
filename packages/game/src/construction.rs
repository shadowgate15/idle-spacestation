//! Building a new station, one stage at a time.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{
    action::Refusal,
    follow_up::Happening,
    launch::Launch,
    log::Event,
    materials::ResourceAmount,
    service::{Operation, Service, ServiceState},
    station::Station,
    tuning,
};

/// One part of the new station.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Stage {
    Frame,
    Reactor,
    LifeSupport,
    Fabrication,
}

impl Stage {
    /// In the order they are built.
    pub const ALL: [Self; 4] = [
        Self::Frame,
        Self::Reactor,
        Self::LifeSupport,
        Self::Fabrication,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Stage::Frame => "Frame",
            Stage::Reactor => "Reactor",
            Stage::LifeSupport => "Life support",
            Stage::Fabrication => "Fabrication",
        }
    }

    /// What the player can know about it, which is the same whether or not it is built yet.
    pub fn view(self) -> StageView {
        StageView {
            stage: self,
            // Stages are declared in the order they are built.
            number: self as usize + 1,
            cost: tuning::stage_cost(self),
            power_needed: tuning::stage_power(self),
            crew_needed: tuning::stage_crew(self),
            duration: tuning::stage_duration(self),
        }
    }
}

/// How far the new station has come.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Construction {
    /// How many stages are finished, which also says which one is next.
    pub(crate) stages_finished: usize,
    /// How much of the work on the next stage is done, as the time it takes at full efficiency. It
    /// is `None` until the player starts that stage. Whole nanoseconds add up to the same however
    /// they are divided, which fractions wouldn't.
    pub(crate) worked: Option<Duration>,
    /// The new station's launch, or `None` before it. A save from before there was any launching
    /// doesn't say.
    #[serde(default)]
    pub(crate) launch: Option<Launch>,
}

impl Construction {
    /// The stage to build once this one, if any, is finished, or `None` when none is left.
    pub(crate) fn next_stage(&self) -> Option<Stage> {
        Stage::ALL.get(self.stages_finished).copied()
    }

    pub(crate) fn stage_under_way(&self) -> Option<Stage> {
        self.worked.and_then(|_| self.next_stage())
    }
}

/// Where construction stands, with only what applies there.
#[derive(Clone, Debug, PartialEq)]
pub enum ConstructionView {
    /// Ready to be brought online.
    Offered,
    /// It waits for the player to start this stage.
    ReadyForStage {
        stage: StageView,
        /// What the station still lacks of the cost. It is empty when the stage is affordable.
        missing: Vec<ResourceAmount>,
    },
    Building {
        stage: StageView,
        /// From 0 to 1.
        progress: f64,
        /// How long it takes from now at the current rate, or `None` when no work is being done.
        time_left: Option<Duration>,
        /// How the work is going, the same as in the list of services.
        operation: Operation,
    },
    /// Every stage is finished, and the new station waits for the player to launch it.
    ReadyToLaunch,
    /// Shut down for good. What is kept of the launch.
    Launched(Launch),
}

/// What the player can know about one stage.
#[derive(Clone, Debug, PartialEq)]
pub struct StageView {
    pub stage: Stage,
    /// Its place in the order, counted from 1.
    pub number: usize,
    pub cost: Vec<ResourceAmount>,
    /// In kW, to work on it fully.
    pub power_needed: f64,
    /// Headcount, to work on it fully.
    pub crew_needed: u64,
    /// How long it takes at full efficiency.
    pub duration: Duration,
}

impl Station {
    /// Whether construction can still be given something to do, or why not.
    pub(crate) fn check_construction_online(&self) -> Result<(), Refusal> {
        match self.services.get(&Service::Construction) {
            None => Err(Refusal::NotOffered),
            Some(ServiceState::Offered) => Err(Refusal::NotOnline),
            Some(ServiceState::ShutDown) => Err(Refusal::AlreadyLaunched),
            Some(ServiceState::Online(_)) => Ok(()),
        }
    }

    pub(crate) fn start_stage(&mut self) -> Result<(), Refusal> {
        self.check_construction_online()?;
        if self.construction.worked.is_some() {
            return Err(Refusal::StageUnderWay);
        }
        let stage = self.construction.next_stage().ok_or(Refusal::NoStageLeft)?;
        self.spend(&tuning::stage_cost(stage))?;
        self.construction.worked = Some(Duration::ZERO);
        self.log.record(Event::StageStarted(stage));
        Ok(())
    }

    /// Does one time step of work on the stage under way, if there is one, and finishes it once all
    /// its work is done.
    pub(crate) fn work_on_stage(&mut self) {
        let work = self.work_per_step();
        let Construction {
            stages_finished,
            worked: Some(worked),
            launch: _,
        } = &mut self.construction
        else {
            return;
        };
        let stage = Stage::ALL[*stages_finished];
        *worked += work;
        if *worked < tuning::stage_duration(stage) {
            return;
        }
        *stages_finished += 1;
        self.construction.worked = None;
        if let Ok(online) = self.online_service_mut(Service::Construction) {
            online.crew = 0;
        }
        self.log.record(Event::StageFinished(stage));
        self.follow_up(Happening::StageFinished);
    }

    /// How much of a stage's work one time step does now.
    fn work_per_step(&self) -> Duration {
        self.running_service(Service::Construction)
            .map_or(Duration::ZERO, |running| {
                tuning::TIME_STEP.mul_f64(self.needs_met(running).efficiency())
            })
    }

    /// How many more steps can pass at the current rate without finishing a stage, or `None` when
    /// any number can.
    pub(crate) fn steps_before_stage_finishes(&self) -> Option<u128> {
        let stage = self.construction.stage_under_way()?;
        let left = tuning::stage_duration(stage).saturating_sub(self.construction.worked?);
        let work = self.work_per_step();
        (!work.is_zero()).then(|| left.as_nanos().div_ceil(work.as_nanos()).saturating_sub(1))
    }

    /// Does the work of this many steps at the current rate, which must be too few to finish.
    pub(crate) fn work_for_steps(&mut self, steps: u128) {
        let work = self.work_per_step().as_nanos() * steps;
        if let Some(worked) = &mut self.construction.worked {
            // It is less than a stage takes, so it fits.
            *worked += Duration::from_nanos(work as u64);
        }
    }

    /// It is `None` until construction is offered.
    pub(crate) fn construction_view(&self) -> Option<ConstructionView> {
        match self.services.get(&Service::Construction)? {
            ServiceState::Offered => return Some(ConstructionView::Offered),
            // It shuts down only by launching, so there always is a record.
            ServiceState::ShutDown => {
                return self
                    .construction
                    .launch
                    .clone()
                    .map(ConstructionView::Launched)
            }
            ServiceState::Online(_) => {}
        }
        let Some(stage) = self.construction.next_stage() else {
            return Some(ConstructionView::ReadyToLaunch);
        };
        let Some(worked) = self.construction.worked else {
            let stage = stage.view();
            return Some(ConstructionView::ReadyForStage {
                missing: self.missing(&stage.cost),
                stage,
            });
        };
        let duration = tuning::stage_duration(stage);
        let rate = self.work_per_step().div_duration_f64(tuning::TIME_STEP);
        let left = duration.saturating_sub(worked).as_secs_f64();
        Some(ConstructionView::Building {
            stage: stage.view(),
            progress: worked.div_duration_f64(duration),
            // At a rate of 0 it would take forever, which isn't a time.
            time_left: Duration::try_from_secs_f64(left / rate).ok(),
            operation: self.operation(self.running_service(Service::Construction)?),
        })
    }
}
