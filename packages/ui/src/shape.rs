use dioxus::prelude::*;
use game::ServiceCondition;

use crate::game_state::use_game;

const SHAPE_CSS: Asset = asset!("/assets/styling/shape.css");

/// The station's shape, in the central area. With nothing online it is a small dot.
#[component]
pub fn Shape() -> Element {
    let game = use_game();
    let anything_online = game
        .view()
        .services
        .iter()
        .any(|service| matches!(service.condition, ServiceCondition::Online(_)));
    let description = if anything_online {
        "The station's shape."
    } else {
        "The station's shape: a small dot, because nothing is online yet."
    };

    rsx! {
        document::Stylesheet { href: SHAPE_CSS }

        div { class: "shape",
            svg {
                role: "img",
                "aria-label": description,
                view_box: "-200 -200 400 400",
                circle { class: "shape-ideal", r: "120" }
                circle { class: "shape-body", r: "24" }
                if !anything_online {
                    text { class: "shape-label", y: "44", "Nothing online yet" }
                }
            }
        }
    }
}
