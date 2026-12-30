use dioxus::prelude::*;

const ACTION_BUTTON_CSS: Asset = asset!("/assets/styling/action_button.css");

/// A wide button for a station's bigger decisions, with room for what they cost and need.
#[component]
pub fn ActionButton(onclick: EventHandler<MouseEvent>, children: Element) -> Element {
    rsx! {
        document::Stylesheet { href: ACTION_BUTTON_CSS }

        button { class: "action-button", r#type: "button", onclick, {children} }
    }
}
