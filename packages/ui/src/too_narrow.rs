use dioxus::prelude::*;

const TOO_NARROW_CSS: Asset = asset!("/assets/styling/too_narrow.css");

/// Takes the place of the game while the screen is too narrow for it, such as a phone held
/// upright or a small window on a tablet. The station keeps running behind it. The stylesheet decides
/// when it shows.
#[component]
pub fn TooNarrow() -> Element {
    rsx! {
        document::Stylesheet { href: TOO_NARROW_CSS }

        section { class: "too-narrow",
            h2 { "I am wider than I am tall." }
            p { class: "too-narrow-turn",
                "Turn me sideways or make my window wider to see all of me. If turning does nothing, the rotation lock is on."
            }
            p { class: "too-narrow-widen", "Make this window wider to see all of me." }
        }
    }
}
