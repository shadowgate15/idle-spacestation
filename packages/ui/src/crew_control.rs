use dioxus::prelude::*;
use game::{Action, Service};

use crate::focus::focus;
use crate::format;
use crate::game_state::use_game;

const CREW_CONTROL_CSS: Asset = asset!("/assets/styling/crew_control.css");

/// Services that need more crew than this show only the count, and can lose crew in large steps.
const MOST_DOTS: u64 = 10;

const LARGE_STEP: u64 = 10;

/// Shows a service's crew, with buttons to place them or, while automation does that, the
/// service's `place` in its order. `autofocus` moves the keyboard to the buttons when they next
/// appear.
#[component]
pub fn CrewControl(
    service: Service,
    crew: u64,
    crew_needed: u64,
    place: Option<&'static str>,
    autofocus: Signal<bool>,
) -> Element {
    let is_large = crew_needed > MOST_DOTS;
    let dots = rsx! {
        if !is_large {
            span { class: "crew-control-dots", "aria-hidden": true,
                for place in 0..crew_needed {
                    span { key: "{place}", class: if place < crew { "filled" } }
                }
            }
        }
    };

    rsx! {
        document::Stylesheet { href: CREW_CONTROL_CSS }

        div {
            class: "crew-control",
            role: "group",
            "aria-label": "Crew for {service.name()}",
            p {
                "Crew "
                strong { "{format::headcount(crew)} of {format::headcount(crew_needed)}" }
            }
            if let Some(place) = place {
                div { class: "crew-control-steps",
                    span { class: "crew-control-place",
                        "Staffed "
                        strong { "{place}" }
                    }
                    {dots}
                }
                // Takes the space of a refusal, so that nothing moves when automation is switched.
                p { class: "crew-control-refusal" }
            } else {
                Steps { service, is_large, autofocus, {dots} }
            }
        }
    }
}

/// Buttons that place a service's crew by hand, followed by its dots, and why the last one pressed
/// did nothing.
#[component]
fn Steps(service: Service, is_large: bool, autofocus: Signal<bool>, children: Element) -> Element {
    let game = use_game();
    let name = service.name();
    let remove = move |count| Action::RemoveCrew { service, count };
    let assign = Action::AssignCrew { service, count: 1 };
    // Assigning stops at what the service needs.
    let fill = Action::AssignCrew {
        service,
        count: u64::MAX,
    };

    // The action is kept rather than its refusal, so the message goes once it no longer applies.
    let mut refused = use_signal(|| None::<Action>);
    let refusal = refused().and_then(|action| game.check(action).err());
    let mut act = move |action| refused.set(game.apply(action).err().map(|_| action));

    rsx! {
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
                "aria-disabled": game.check(assign).is_err(),
                onclick: move |_| act(assign),
                onmounted: move |event| {
                    if autofocus.replace(false) {
                        focus(Some(event.data()));
                    }
                },
                "+"
            }
            button {
                class: "crew-control-step large",
                r#type: "button",
                "aria-label": "Fill {name} with unassigned crew",
                "aria-disabled": game.check(fill).is_err(),
                onclick: move |_| act(fill),
                "Fill"
            }
            {children}
        }
        p { class: "crew-control-refusal", role: "status",
            if let Some(refusal) = refusal {
                "{refusal}"
            }
        }
    }
}
