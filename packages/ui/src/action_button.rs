use dioxus::prelude::*;

const ACTION_BUTTON_CSS: Asset = asset!("/assets/styling/action_button.css");

/// A wide button for a station's bigger decisions, with room for what they cost and need.
#[component]
pub fn ActionButton(
    /// Looks unavailable but stays focusable, so that what it says can still be reached.
    #[props(default)]
    disabled: bool,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: ACTION_BUTTON_CSS }

        button {
            class: "action-button",
            r#type: "button",
            "aria-disabled": disabled,
            onmounted,
            onclick,
            {children}
        }
    }
}
