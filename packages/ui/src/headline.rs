use dioxus::prelude::*;

use crate::game_state::use_game;

const HEADLINE_CSS: Asset = asset!("/assets/styling/headline.css");

/// What the station says about itself, beside its name.
#[component]
pub fn Headline() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        document::Stylesheet { href: HEADLINE_CSS }

        header { class: "headline",
            p { class: "headline-text", "I am awake. Fabrication is the only part I can reach." }
            h1 { class: "headline-station", "{view.name}" }
        }
    }
}
