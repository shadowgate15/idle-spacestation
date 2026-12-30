use dioxus::prelude::*;

const SHAPE_CSS: Asset = asset!("/assets/styling/shape.css");

/// The station's shape, in the central area. With nothing online it is a small dot.
#[component]
pub fn Shape() -> Element {
    rsx! {
        document::Stylesheet { href: SHAPE_CSS }

        div { class: "shape",
            svg {
                role: "img",
                "aria-label": "The station's shape: a small dot, because nothing is online yet.",
                view_box: "-200 -200 400 400",
                circle { class: "shape-ideal", r: "120" }
                circle { class: "shape-body", r: "24" }
                text { class: "shape-label", y: "44", "Nothing online yet" }
            }
        }
    }
}
