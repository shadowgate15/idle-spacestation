use dioxus::prelude::*;

use crate::format;
use crate::game_state::use_game;

/// The Materials stockpile and its rate.
#[component]
pub fn Materials() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section { class: "strip-materials",
            h3 { class: "strip-title", "Materials" }
            p { class: "strip-figure", "{format::amount(view.materials.stock)}" }
            if view.materials.rate > 0.0 {
                p { "+{format::rate(view.materials.rate)}" }
            } else {
                p { "None being made" }
            }
        }
    }
}
