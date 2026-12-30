use dioxus::prelude::*;

use crate::format;
use crate::game_state::use_game;

/// Power generated against power wanted.
#[component]
pub fn Power() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section {
            h3 { class: "strip-title", "Power" }
            if view.power.wanted > 0.0 {
                p { "{format::power(view.power.wanted)} wanted" }
            } else {
                p { "Nothing is asking for power" }
            }
        }
    }
}
