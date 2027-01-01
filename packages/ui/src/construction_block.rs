use dioxus::prelude::*;
use game::{ConstructionView, Service, Stage};

use crate::focus::focus_if_lost;
use crate::game_state::use_game;
use crate::launch::{LaunchForm, Launched};
use crate::service_block::{Block, Offer, Running};
use crate::stage::{StageProgress, StartStageButton};

const SERVICE: Service = Service::Construction;

/// Construction's name, state and controls, from its offer to after the launch. It shows nothing
/// until it is offered.
#[component]
pub fn ConstructionBlock() -> Element {
    let game = use_game();
    let just_changed = use_signal(|| false);
    // Whether the crew and power controls had the focus last, though something may have it since.
    let mut controls_focused = use_signal(|| false);

    let Some(construction) = game.view().construction.clone() else {
        return rsx! {};
    };
    let stages = Stage::ALL.len();
    let efficiency = match &construction {
        ConstructionView::Offered | ConstructionView::Launched(_) => 0.0,
        ConstructionView::ReadyForStage { .. } | ConstructionView::ReadyToLaunch => 1.0,
        ConstructionView::Building { operation, .. } => operation.efficiency,
    };

    rsx! {
        Block { service: SERVICE, efficiency,
            match construction {
                ConstructionView::Offered => rsx! {
                    Offer {
                        service: SERVICE,
                        needs: "Needs nothing until you start building",
                        just_changed,
                    }
                },
                ConstructionView::ReadyForStage { stage, missing } => rsx! {
                    WaitingForPlayer { controls_focused,
                        // The spaces that don't break keep "2 of 4" on one line.
                        "Online. Waiting for you to start stage\u{a0}{stage.number}\u{a0}of\u{a0}{stages}."
                    }
                    StartStageButton { stage, missing, autofocus: just_changed }
                },
                ConstructionView::Building { stage, progress, time_left, operation } => {
                    rsx! {
                        Running {
                            service: SERVICE,
                            operation,
                            power_needed: stage.power_needed,
                            crew_needed: stage.crew_needed,
                            level: "Stage {stage.number} of {stages}",
                            just_changed,
                            oncontrolfocus: move |()| controls_focused.set(true),
                        }
                        StageProgress { stage: stage.stage, progress, time_left }
                    }
                }
                ConstructionView::ReadyToLaunch => rsx! {
                    WaitingForPlayer { controls_focused, "Online. The new station is ready." }
                    LaunchForm {}
                },
                ConstructionView::Launched(launch) => rsx! {
                    Launched { name: launch.name }
                },
            }
        }
    }
}

/// Says what construction waits for while no stage is under way.
///
/// The crew and power controls disappear when a stage finishes. If they had the focus, it moves to
/// this text. It doesn't move to the button below, because a player still pressing a control would
/// start a stage without meaning to.
#[component]
fn WaitingForPlayer(controls_focused: Signal<bool>, children: Element) -> Element {
    rsx! {
        p {
            class: "service-offer",
            tabindex: -1,
            onmounted: move |event: MountedEvent| {
                if controls_focused.replace(false) {
                    focus_if_lost(event.data());
                }
            },
            {children}
        }
    }
}
