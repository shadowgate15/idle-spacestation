use dioxus::prelude::*;

/// The Materials stockpile and its rate.
#[component]
pub fn Materials() -> Element {
    rsx! {
        section {
            h3 { class: "strip-title", "Materials" }
            p { "None being made" }
        }
    }
}
