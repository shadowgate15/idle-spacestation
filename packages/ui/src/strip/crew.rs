use dioxus::prelude::*;

use crate::automation::AutomationButton;
use crate::format;
use crate::game_state::use_game;

/// Headcount, room, unassigned crew and the next arrivals, and how far a lack of room slows them.
#[component]
pub fn Crew() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section { class: "strip-crew",
            h3 { class: "strip-title", "Crew" }
            p { class: "strip-figure", "{format::headcount(view.crew.headcount)}" }
            p {
                "Room for {format::amount(view.crew.room)}"
                if view.crew.on_reserves {
                    ", on reserves"
                }
            }
            p {
                if view.crew.unassigned > 0 {
                    strong { "{format::headcount(view.crew.unassigned)} unassigned" }
                } else {
                    "None unassigned"
                }
            }
            if let Some(due) = view.crew.next_arrival {
                p { "{format::headcount(view.crew.arriving)} due in {format::countdown(due)}" }
            } else {
                p { "No room for arrivals" }
            }
            if view.crew.effectiveness < 1.0 {
                p {
                    strong { "Too crowded: work at {format::percent(view.crew.effectiveness)}" }
                }
            }
            AutomationButton {}
        }
    }
}
