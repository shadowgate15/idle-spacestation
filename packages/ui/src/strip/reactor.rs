use dioxus::prelude::*;
use game::ReactorCooling;

use crate::format;
use crate::game_state::use_game;

fn describe(cooling: ReactorCooling) -> &'static str {
    match cooling {
        ReactorCooling::Offline => "At its minimum output",
        ReactorCooling::HoldingBack => "Held back by cooling",
        ReactorCooling::Enough => "Fully cooled",
    }
}

/// The reactor's output against its capacity.
#[component]
pub fn Reactor() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section { class: "strip-reactor",
            h3 { class: "strip-title", "Reactor, level {format::amount(view.reactor.level as f64)}" }
            p { class: "strip-figure", "{format::power(view.reactor.output)}" }
            p { "of {format::power(view.reactor.capacity)} capacity" }
            p { "{describe(view.reactor.cooling)}" }
        }
    }
}
