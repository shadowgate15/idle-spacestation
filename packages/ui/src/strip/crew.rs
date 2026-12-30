use dioxus::prelude::*;

/// Headcount, room, unassigned crew and the next arrival.
#[component]
pub fn Crew() -> Element {
    rsx! {
        section {
            h3 { class: "strip-title", "Crew" }
            p { class: "strip-figure", "2" }
            p { "On emergency reserves" }
        }
    }
}
