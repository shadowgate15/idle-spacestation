use dioxus::prelude::*;

/// The reactor's output against its capacity.
#[component]
pub fn Reactor() -> Element {
    rsx! {
        section {
            h3 { class: "strip-title", "Reactor" }
            p { "At its minimum output" }
        }
    }
}
