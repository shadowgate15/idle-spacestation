use dioxus::prelude::*;
use game::{Action, StageCondition, StageView};

use crate::action_button::ActionButton;
use crate::focus::focus;
use crate::format;
use crate::game_state::use_game;

const STAGE_CSS: Asset = asset!("/assets/styling/stage.css");

/// Starts the new station's next stage, and shows what it costs, needs and takes. It takes the
/// place of the button that brought construction online, and the crew controls take its own, so
/// `autofocus` moves the keyboard along with them.
#[component]
pub fn StartStageButton(stage: StageView, autofocus: Signal<bool>) -> Element {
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
