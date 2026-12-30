use dioxus::prelude::*;

const LOG_CSS: Asset = asset!("/assets/styling/log.css");

/// The station's log, newest line first.
#[component]
pub fn Log() -> Element {
    rsx! {
        document::Stylesheet { href: LOG_CSS }

        section { class: "log", role: "log", "aria-label": "Station log",
            ol {
                li { "Power-up complete. I appear to be a space station. This explains the view." }
            }
        }
    }
}
