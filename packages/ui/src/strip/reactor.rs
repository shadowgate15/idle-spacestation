use dioxus::prelude::*;

use crate::format;
use crate::game_state::use_game;

/// The reactor's output against its capacity.
#[component]
pub fn Reactor() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section {
            h3 { class: "strip-title", "Reactor, level {format::amount(view.reactor.level as f64)}" }
            p { class: "strip-figure", "{format::power(view.reactor.output)}" }
            p { "of {format::power(view.reactor.capacity)} capacity" }
            p { "At its minimum output" }
        }
    }
}
