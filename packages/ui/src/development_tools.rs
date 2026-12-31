//! What helps while developing: which commit this is, and a way to skip ahead. Release builds leave
//! this module out.

use std::time::Duration;

use dioxus::prelude::*;

use crate::game_state::use_game;

const DEVELOPMENT_TOOLS_CSS: Asset = asset!("/assets/styling/development_tools.css");

/// The commit this was built from, which `build.rs` works out.
const BUILT_FROM: &str = env!("BUILT_FROM");

const MINUTES: [u64; 3] = [1, 10, 60];

#[component]
pub fn DevelopmentTools() -> Element {
    rsx! {
        document::Stylesheet { href: DEVELOPMENT_TOOLS_CSS }

        div { class: "development-tools",
            span { class: "built-from", {BUILT_FROM} }
            FastForward {}
        }
    }
}

#[component]
fn FastForward() -> Element {
    let game = use_game();

    rsx! {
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
