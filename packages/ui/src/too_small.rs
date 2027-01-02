use dioxus::prelude::*;

const TOO_SMALL_CSS: Asset = asset!("/assets/styling/too_small.css");

/// Takes the place of the game while the window is too small for any layout. The station keeps
/// running behind it. The stylesheet decides when it shows.
#[component]
pub fn TooSmall() -> Element {
    rsx! {
        document::Stylesheet { href: TOO_SMALL_CSS }

        section { class: "too-small",
            h2 { "There is more of me than this." }
            p { "Make this window bigger to see all of me." }
            p { class: "too-small-turn", "On a phone, turn me sideways." }
        }
    }
}
