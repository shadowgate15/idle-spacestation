use dioxus::prelude::*;
use game::{Action, StageCondition, StageView};

use crate::action_button::ActionButton;
use crate::focus::{focus, focus_if_lost};
use crate::format;
use crate::game_state::use_game;
use crate::launch::LaunchForm;

const STAGE_CSS: Asset = asset!("/assets/styling/stage.css");

/// What construction shows while no stage is under way: how far the new station has come and, until
/// every stage is finished, the button that starts the `next` one. After that it is what launches the
/// new station.
///
/// The crew and power controls disappear when a stage finishes. If they had the focus, it moves to
/// the text that says so. It doesn't move to the button, because a player still pressing a control
/// would start a stage without meaning to.
#[component]
pub fn NoStageUnderWay(
    next: Option<StageView>,
    /// How many stages there are.
    stages: usize,
    autofocus: Signal<bool>,
    controls_focused: Signal<bool>,
) -> Element {
    rsx! {
        p {
            class: "service-offer",
            tabindex: -1,
            onmounted: move |event: MountedEvent| {
                if controls_focused.replace(false) {
                    focus_if_lost(event.data());
                }
            },
            if let Some(stage) = &next {
                // The spaces that don't break keep "2 of 4" on one line.
                "Online. Waiting for you to start stage\u{a0}{stage.number}\u{a0}of\u{a0}{stages}."
            } else {
                "Online. The new station is ready."
            }
        }
        if let Some(stage) = next {
            StartStageButton { stage, autofocus }
        } else {
            LaunchForm {}
        }
    }
}

/// Starts the new station's next stage, and shows what it costs, needs and takes. It takes the
/// place of the button that brought construction online, and the crew controls take its own, so
/// `autofocus` moves the keyboard along with them.
#[component]
fn StartStageButton(stage: StageView, autofocus: Signal<bool>) -> Element {
    let game = use_game();
    let StageCondition::Next { missing } = &stage.condition else {
        return rsx! {};
    };

    rsx! {
        ActionButton {
            disabled: game.check(Action::StartStage).is_err(),
            onmounted: move |event: MountedEvent| {
                if autofocus.replace(false) {
                    focus(Some(event.data()));
                }
            },
            onclick: move |_| {
                // A refusal needs no message: the button already says what is missing.
                autofocus.set(game.apply(Action::StartStage).is_ok());
            },
            span { class: "action-button-line",
                span { "Start the {stage.stage.name().to_lowercase()}" }
                span { "{format::cost(&stage.cost)}" }
            }
            span { class: "action-button-line",
                span { "Takes {format::time_away(stage.duration)} at full efficiency" }
                strong { "{format::affordability(missing)}" }
            }
            span { class: "action-button-line",
                span {
                    "Needs {format::power(stage.power_needed)}, {format::headcount(stage.crew_needed)} crew"
                }
            }
        }
    }
}

/// How far the stage under way has come, and how long is left at the current rate.
#[component]
pub fn StageProgress(stage: StageView) -> Element {
    let StageCondition::UnderWay {
        progress,
        time_left,
    } = &stage.condition
    else {
        return rsx! {};
    };
    let done = format::percent_done(*progress);
    let left = match time_left {
        Some(time) => format!("{} left", format::time_left(*time)),
        None => "Paused".to_string(),
    };

    rsx! {
        document::Stylesheet { href: STAGE_CSS }

        div { class: "stage-progress",
            p {
                span { "{stage.stage.name()} {done} built" }
                strong { "{left}" }
            }
            div {
                class: "stage-progress-track",
                role: "progressbar",
                "aria-label": "{stage.stage.name()}",
                "aria-valuemin": "0",
                "aria-valuemax": "100",
                "aria-valuenow": "{(progress * 100.0).floor()}",
                "aria-valuetext": "{done} built, {left}",
                style: "--built: {progress}",
            }
        }
    }
}
