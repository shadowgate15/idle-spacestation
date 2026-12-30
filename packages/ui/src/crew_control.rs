use dioxus::prelude::*;
use game::{Action, Service};

use crate::format;
use crate::game_state::use_game;

const CREW_CONTROL_CSS: Asset = asset!("/assets/styling/crew_control.css");

/// Services that need more crew than this show only the count.
const MOST_DOTS: u64 = 10;

/// Assigns and removes a service's crew. `autofocus` moves the keyboard here when it appears.
#[component]
pub fn CrewControl(service: Service, crew: u64, crew_needed: u64, autofocus: bool) -> Element {
    let game = use_game();
    let name = service.name();
    let assign = Action::AssignCrew { service, count: 1 };
    let remove = Action::RemoveCrew { service, count: 1 };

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
                button {
                    class: "crew-control-step",
                    r#type: "button",
                    "aria-label": "Remove 1 crew from {name}",
                    "aria-disabled": game.check(remove).is_err(),
                    onclick: move |_| act(remove),
                    "−"
                }
                button {
                    class: "crew-control-step",
                    r#type: "button",
                    "aria-label": "Assign 1 crew to {name}",
                    "aria-disabled": game.check(assign).is_err(),
                    onclick: move |_| act(assign),
                    onmounted: move |event| async move {
                        if autofocus {
                            // Failing only leaves the focus where it was.
                            _ = event.set_focus(true).await;
                        }
                    },
                    "+"
                }
                if crew_needed <= MOST_DOTS {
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
