//! A way to skip ahead while developing. Release builds leave this module out.

use std::time::Duration;

use dioxus::prelude::*;

use crate::game_state::use_game;

const FAST_FORWARD_CSS: Asset = asset!("/assets/styling/fast_forward.css");

const MINUTES: [u64; 3] = [1, 10, 60];

#[component]
pub fn FastForward() -> Element {
    let game = use_game();

    rsx! {
        document::Stylesheet { href: FAST_FORWARD_CSS }

        div {
            class: "fast-forward",
            role: "group",
            "aria-label": "Fast-forward",
            span { "Fast-forward" }
            for minutes in MINUTES {
                button {
                    key: "{minutes}",
                    class: "fast-forward-button",
                    r#type: "button",
                    onclick: move |_| game.advance(Duration::from_secs(minutes * 60)),
                    "+{minutes} min"
                }
            }
        }
    }
}
