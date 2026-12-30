use dioxus::prelude::*;

use crate::game_state::use_game;

const LOG_CSS: Asset = asset!("/assets/styling/log.css");

/// The station's log, newest line first. Older lines scroll, so it can take focus from the
/// keyboard, but a new line never moves focus.
#[component]
pub fn Log() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        document::Stylesheet { href: LOG_CSS }

        section {
            class: "log",
            role: "log",
            "aria-label": "Station log",
            tabindex: "0",
            ol {
                for line in view.log.iter() {
                    li { key: "{line}", "{line}" }
                }
            }
        }
    }
}
