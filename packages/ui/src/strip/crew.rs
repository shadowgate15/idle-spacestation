use dioxus::prelude::*;

use crate::game_state::use_game;

/// Headcount, room, unassigned crew and the next arrival.
#[component]
pub fn Crew() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section {
            h3 { class: "strip-title", "Crew" }
            p { class: "strip-figure", "{view.crew.headcount}" }
            p { "On emergency reserves" }
            p { "{view.crew.unassigned} unassigned" }
        }
    }
}
