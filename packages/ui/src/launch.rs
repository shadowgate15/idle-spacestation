//! Launching the new station, the closing screen that follows and what construction shows from then on.

use dioxus::prelude::*;
use game::{another_name, Action, Launch, View};

use crate::action_button::ActionButton;
use crate::dialog::Dialog;
use crate::focus::{use_focus_after, Mounted};
use crate::format;
use crate::game_state::use_game;
use crate::saving::name_choice;

const LAUNCH_CSS: Asset = asset!("/assets/styling/launch.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Whether the closing screen is open. It opens at the launch, and again whenever the player asks.
#[derive(Clone, Copy)]
pub struct ClosingScreenState {
    is_open: Signal<bool>,
}

impl ClosingScreenState {
    /// Reading it subscribes the component to changes.
    pub fn is_open(&self) -> bool {
        (self.is_open)()
    }
}

pub fn use_closing_screen_provider() -> ClosingScreenState {
    let is_open = use_signal(|| false);
    use_context_provider(|| ClosingScreenState { is_open })
}

/// What is kept of the launch, or `None` before it.
fn launch_record(view: &View) -> Option<&Launch> {
    view.construction.as_ref()?.launch.as_ref()
}

/// Names the finished new station and launches it. Only the button launches, and not Enter in the
/// name, because there is no going back.
#[component]
pub fn LaunchForm() -> Element {
    let game = use_game();
    let mut is_open = use_context::<ClosingScreenState>().is_open;
    let mut name = use_signal(|| another_name(name_choice(), &game.view().name).to_string());
    let refusal = game.check(Action::Launch { name: &name() }).err();

    rsx! {
        document::Stylesheet { href: LAUNCH_CSS }

        div { class: "launch-name",
            label { r#for: "new-station-name", "Its name" }
            input {
                id: "new-station-name",
                r#type: "text",
                autocomplete: "off",
                spellcheck: false,
                enterkeyhint: "done",
                "aria-describedby": "new-station-name-refusal",
                "aria-invalid": refusal.is_some(),
                value: "{name}",
                oninput: move |event| name.set(event.value()),
            }
        }
        p {
            id: "new-station-name-refusal",
            class: "launch-refusal",
            role: "status",
            if let Some(refusal) = refusal {
                "{refusal}"
            }
        }
        ActionButton {
            disabled: refusal.is_some(),
            onclick: move |_| {
                // A refusal is already shown under the name.
                if game.apply(Action::Launch { name: &name() }).is_ok() {
                    is_open.set(true);
                }
            },
            span { class: "action-button-line",
                span { "Launch the new station" }
            }
            span { class: "action-button-line",
                span { "Two of the crew leave with it, for good" }
            }
        }
    }
}

/// What construction shows after the launch.
#[component]
pub fn Launched() -> Element {
    let game = use_game();
    let mut is_open = use_context::<ClosingScreenState>().is_open;
    let mut button = use_signal(|| Mounted::None);
    use_focus_after(is_open.into(), button);

    let view = game.view();
    let Some(launch) = launch_record(&view) else {
        return rsx! {};
    };

    rsx! {
        document::Stylesheet { href: LAUNCH_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        p { class: "service-offer launched", "Shut down. Its new station has launched:" }
        p { class: "launched-name", "{launch.name}" }
        button {
            class: "small-button launched-farewell",
            r#type: "button",
            "aria-haspopup": "dialog",
            onmounted: move |event| button.set(Some(event.data())),
            onclick: move |_| is_open.set(true),
            "Read the farewell"
        }
    }
}

/// Says farewell to the new station and sums up the run, leaving out what was never recorded.
#[component]
pub fn ClosingScreen() -> Element {
    let game = use_game();
    let mut is_open = use_context::<ClosingScreenState>().is_open;
    let mut close_button = use_signal(|| Mounted::None);

    if !is_open() {
        return rsx! {};
    }
    let view = game.view();
    let Some(launch) = launch_record(&view) else {
        return rsx! {};
    };

    rsx! {
        document::Stylesheet { href: LAUNCH_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        Dialog {
            labelled_by: "closing-title",
            first_control: close_button,
            last_control: close_button,
            onclose: move |_| is_open.set(false),
            h2 { id: "closing-title", class: "closing-title", "{launch.name} has launched" }
            p { class: "closing-farewell", "{launch.farewell()}" }
            ul { class: "closing-facts",
                if let Some(lasted) = launch.lasted {
                    li {
                        strong { "{format::time_away(lasted)}" }
                        "since I woke"
                    }
                }
                if let Some(made) = launch.materials_made {
                    li {
                        strong { "{format::amount(made)}" }
                        "Materials made"
                    }
                }
                li {
                    strong { "{format::amount(launch.upgrades as f64)}" }
                    "upgrades bought"
                }
                li {
                    strong { "{format::headcount(launch.crew)}" }
                    "crew still aboard"
                }
            }
            button {
                class: "small-button",
                r#type: "button",
                onmounted: move |event| close_button.set(Some(event.data())),
                onclick: move |_| is_open.set(false),
                "Continue"
            }
        }
    }
}
