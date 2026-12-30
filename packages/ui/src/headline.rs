use dioxus::prelude::*;

const HEADLINE_CSS: Asset = asset!("/assets/styling/headline.css");

/// What the station says about itself, beside its name.
#[component]
pub fn Headline() -> Element {
    rsx! {
        document::Stylesheet { href: HEADLINE_CSS }

        header { class: "headline",
            p { class: "headline-text", "I am awake. Fabrication is the only part I can reach." }
            h1 { class: "headline-station", "Long Patience" }
        }
    }
}
