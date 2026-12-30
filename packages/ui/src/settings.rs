use std::rc::Rc;

use dioxus::prelude::*;
use game::{Action, Refusal};

use crate::appearance::{use_appearance, Appearance};
use crate::game_state::use_game;

const SETTINGS_CSS: Asset = asset!("/assets/styling/settings.css");

type Mounted = Option<Rc<MountedData>>;

/// Moves the keyboard to an element. Failing only leaves the focus where it was.
fn focus(element: Mounted) {
    if let Some(element) = element {
        spawn(async move {
            _ = element.set_focus(true).await;
        });
    }
}

/// Opens and closes the settings panel. The station keeps running behind it.
#[component]
pub fn Settings() -> Element {
    let mut open = use_signal(|| false);
    let mut toggle = use_signal(|| Mounted::None);
    // The panel takes the focus with it when it goes, so the focus returns to where it came from.
    let mut close = move || {
        open.set(false);
        focus(toggle());
    };

    rsx! {
        document::Stylesheet { href: SETTINGS_CSS }

        div {
            onkeydown: move |event| {
                if open() && event.key() == Key::Escape {
                    close();
                }
            },
            button {
                class: "settings-button",
                r#type: "button",
                "aria-expanded": open(),
                onmounted: move |event| toggle.set(Some(event.data())),
                onclick: move |_| open.toggle(),
                "Settings"
            }
            if open() {
                Panel { onclose: move |_| close() }
            }
        }
    }
}

#[component]
fn Panel(onclose: EventHandler) -> Element {
    rsx! {
        section {
            class: "settings",
            "aria-label": "Settings",
            tabindex: -1,
            onmounted: move |event| focus(Some(event.data())),
            StationName {}
            AppearanceChoice {}
            StartOver { ondone: onclose }
            button {
                class: "settings-button",
                r#type: "button",
                onclick: move |_| onclose.call(()),
                "Close"
            }
        }
    }
}

#[component]
fn StationName() -> Element {
    let game = use_game();
    let mut name = use_signal(|| game.view().name.clone());
    let mut outcome = use_signal(|| None::<Result<(), Refusal>>);

    rsx! {
        form {
            onsubmit: move |event| {
                event.prevent_default();
                let renamed = game.apply(Action::Rename { name: &name() });
                if renamed.is_ok() {
                    name.set(game.view().name.clone());
                }
                outcome.set(Some(renamed));
            },
            label { class: "settings-title", r#for: "station-name", "Station name" }
            div { class: "settings-row",
                input {
                    id: "station-name",
                    class: "settings-name",
                    r#type: "text",
                    autocomplete: "off",
                    spellcheck: false,
                    "aria-describedby": "station-name-outcome",
                    value: "{name}",
                    oninput: move |event| {
                        name.set(event.value());
                        outcome.set(None);
                    },
                }
                button { class: "settings-button", r#type: "submit", "Rename" }
            }
            p {
                id: "station-name-outcome",
                class: "settings-outcome",
                role: "status",
                match outcome() {
                    None => rsx! {},
                    Some(Ok(())) => rsx! { "Renamed." },
                    Some(Err(refusal)) => rsx! { "{refusal}" },
                }
            }
        }
    }
}

#[component]
fn AppearanceChoice() -> Element {
    let (appearance, choose) = use_appearance();

    rsx! {
        fieldset { class: "settings-appearance",
            legend { class: "settings-title", "Appearance" }
            div { class: "settings-row",
                for choice in Appearance::ALL {
                    label { key: "{choice.name()}",
                        input {
                            r#type: "radio",
                            name: "appearance",
                            value: choice.name(),
                            checked: appearance() == choice,
                            onchange: move |_| choose.call(choice),
                        }
                        match choice {
                            Appearance::System => "System",
                            Appearance::Light => "Light",
                            Appearance::Dark => "Dark",
                        }
                    }
                }
            }
        }
    }
}

/// Starts a new station, once the player has confirmed it.
#[component]
fn StartOver(ondone: EventHandler) -> Element {
    let game = use_game();
    let mut confirming = use_signal(|| false);
    let mut ask = use_signal(|| Mounted::None);

    rsx! {
        div {
            button {
                class: "settings-button",
                r#type: "button",
                "aria-expanded": confirming(),
                onmounted: move |event| ask.set(Some(event.data())),
                onclick: move |_| confirming.toggle(),
                "Start over"
            }
            if confirming() {
                div {
                    class: "settings-confirm",
                    role: "group",
                    "aria-labelledby": "start-over-question",
                    p { id: "start-over-question",
                        "Replace {game.view().name} with a new station? It can't be brought back."
                    }
                    div { class: "settings-row",
                        // The safe answer has the focus, so a stray key press loses nothing.
                        button {
                            class: "settings-button",
                            r#type: "button",
                            "aria-describedby": "start-over-question",
                            onmounted: move |event| focus(Some(event.data())),
                            onclick: move |_| {
                                confirming.set(false);
                                focus(ask());
                            },
                            "Keep this station"
                        }
                        button {
                            class: "settings-button settings-replace",
                            r#type: "button",
                            onclick: move |_| {
                                game.start_over();
                                ondone.call(());
                            },
                            "Replace it"
                        }
                    }
                }
            }
        }
    }
}
