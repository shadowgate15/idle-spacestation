use dioxus::prelude::*;

const SERVICE_BLOCK_CSS: Asset = asset!("/assets/styling/service_block.css");

/// A service's fixed corner of the screen. The lower right is kept free for a fourth service.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    UpperLeft,
    LowerLeft,
    UpperRight,
}

impl Place {
    fn class(self) -> &'static str {
        match self {
            Place::UpperLeft => "upper-left",
            Place::LowerLeft => "lower-left",
            Place::UpperRight => "upper-right",
        }
    }
}

/// One service's name, state and controls.
#[component]
pub fn ServiceBlock(name: String, place: Place) -> Element {
    rsx! {
        document::Stylesheet { href: SERVICE_BLOCK_CSS }

        section { class: "service-block {place.class()}",
            h2 { class: "service-name", "{name}" }
            p { class: "service-state", "Offline" }
        }
    }
}
