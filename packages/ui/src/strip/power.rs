use dioxus::prelude::*;

/// Power generated against power wanted.
#[component]
pub fn Power() -> Element {
    rsx! {
        section {
            h3 { class: "strip-title", "Power" }
            p { "Nothing is asking for power" }
        }
    }
}
