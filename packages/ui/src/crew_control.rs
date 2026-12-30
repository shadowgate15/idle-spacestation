use dioxus::prelude::*;
use game::{Action, Service};

use crate::format;
use crate::game_state::use_game;

const CREW_CONTROL_CSS: Asset = asset!("/assets/styling/crew_control.css");

/// Services that need more crew than this show only the count, and can be staffed in large steps.
const MOST_DOTS: u64 = 10;

const LARGE_STEP: u64 = 10;

/// Assigns and removes a service's crew. `autofocus` moves the keyboard here when it appears.
#[component]
pub fn CrewControl(service: Service, crew: u64, crew_needed: u64, autofocus: bool) -> Element {
    let game = use_game();
    let name = service.name();
    let assign = move |count| Action::AssignCrew { service, count };
    let remove = move |count| Action::RemoveCrew { service, count };
    let is_large = crew_needed > MOST_DOTS;

    // The action is kept rather than its refusal, so the message goes once it no longer applies.
    let mut refused = use_signal(|| None::<Action>);
    let refusal = refused().and_then(|action| game.check(action).err());
    let mut act = move |action| refused.set(game.apply(action).err().map(|_| action));

    rsx! {
        document::Stylesheet { href: CREW_CONTROL_CSS }

        div {
            class: "crew-control",
            role: "group",
            "aria-label": "Crew for {name}",
            p {
                "Crew "
                strong { "{format::headcount(crew)} of {format::headcount(crew_needed)}" }
            }
            div { class: "crew-control-steps",
                if is_large {
                    button {
                        class: "crew-control-step large",
                        r#type: "button",
                        "aria-label": "Remove up to {LARGE_STEP} crew from {name}",
                        "aria-disabled": game.check(remove(LARGE_STEP)).is_err(),
                        onclick: move |_| act(remove(LARGE_STEP)),
                        "−{LARGE_STEP}"
                    }
                }
                button {
                    class: "crew-control-step",
                    r#type: "button",
                    "aria-label": "Remove 1 crew from {name}",
                    "aria-disabled": game.check(remove(1)).is_err(),
                    onclick: move |_| act(remove(1)),
                    "−"
                }
                button {
                    class: "crew-control-step",
                    r#type: "button",
                    "aria-label": "Assign 1 crew to {name}",
                    "aria-disabled": game.check(assign(1)).is_err(),
                    onclick: move |_| act(assign(1)),
                    onmounted: move |event| async move {
                        if autofocus {
                            // Failing only leaves the focus where it was.
                            _ = event.set_focus(true).await;
                        }
                    },
                    "+"
                }
                if is_large {
                    button {
                        class: "crew-control-step large",
                        r#type: "button",
                        "aria-label": "Assign up to {LARGE_STEP} crew to {name}",
                        "aria-disabled": game.check(assign(LARGE_STEP)).is_err(),
                        onclick: move |_| act(assign(LARGE_STEP)),
                        "+{LARGE_STEP}"
                    }
                } else {
                    span { class: "crew-control-dots", "aria-hidden": true,
                        for place in 0..crew_needed {
                            span {
                                key: "{place}",
                                class: if place < crew { "filled" },
                            }
                        }
                    }
                }
            }
            p { class: "crew-control-refusal", role: "status",
                if let Some(refusal) = refusal {
                    "{refusal}"
                }
            }
        }
    }
}
