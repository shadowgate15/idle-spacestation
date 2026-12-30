use dioxus::prelude::*;

use crate::game_state::use_game;
use crate::notice::Notice;
use crate::settings::Settings;

const HEADLINE_CSS: Asset = asset!("/assets/styling/headline.css");

/// What the station says about itself, beside its name.
#[component]
pub fn Headline() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        document::Stylesheet { href: HEADLINE_CSS }

        header { class: "headline",
            div {
                p { class: "headline-text", "I am awake. Fabrication is the only part I can reach." }
                Notice {}
            }
            div { class: "headline-station",
                h1 { "{view.name}" }
                Settings {}
            }
        }
    }
}
