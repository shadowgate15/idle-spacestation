use dioxus::prelude::*;
use game::{Action, Refusal};

use crate::appearance::{use_appearance, Appearance};
use crate::copied_station::AnotherDevice;
use crate::focus::{focus, Mounted};
use crate::game_state::use_game;
use crate::panels::{use_shown_panel, Panel as ScreenPanel};
use crate::sound::{use_sound_settings, SoundSettings, CAN_PLAY_IN_BACKGROUND};

const SETTINGS_CSS: Asset = asset!("/assets/styling/settings.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Opens and closes the settings panel. The station keeps running behind it.
#[component]
pub fn Settings() -> Element {
    let shown = use_shown_panel();
    let mut open = use_signal(|| false);
    let mut toggle = use_signal(|| Mounted::None);
    // The panel takes the focus with it when it goes, so the focus returns to where it came from.
    let mut close = move || {
        open.set(false);
        focus(toggle());
    };

    rsx! {
        document::Stylesheet { href: SETTINGS_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        div {
            onkeydown: move |event| {
                if open() && event.key() == Key::Escape {
                    close();
                }
            },
            button {
                class: "small-button",
                r#type: "button",
                "aria-expanded": open(),
                onmounted: move |event| toggle.set(Some(event.data())),
                onclick: move |_| {
                    // A compact screen has the settings here. The screen may turn into one while
                    // they are open, such as when a keyboard takes part of it.
                    shown.show(ScreenPanel::Station);
                    open.toggle();
                },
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
            SoundChoices {}
            AnotherDevice { onreplaced: onclose }
            StartOver { ondone: onclose }
            button {
                class: "small-button",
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
                button { class: "small-button", r#type: "submit", "Rename" }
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
        fieldset { class: "settings-group",
            legend { class: "settings-title", "Appearance" }
            div { class: "settings-row",
                for choice in Appearance::ALL {
                    label { key: "{choice.name()}", class: "settings-option",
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

#[component]
fn SoundChoices() -> Element {
    let (mut settings, store) = use_sound_settings();
    let SoundSettings {
        hum_volume,
        event_volume,
        is_muted,
        plays_in_background,
    } = settings();

    rsx! {
        fieldset { class: "settings-group",
            legend { class: "settings-title", "Sound" }
            Volume {
                id: "hum-volume",
                name: "Hum",
                percent: hum_volume,
                onchange: move |percent| settings.write().hum_volume = percent,
                onchosen: store,
            }
            Volume {
                id: "event-volume",
                name: "Events",
                percent: event_volume,
                onchange: move |percent| settings.write().event_volume = percent,
                onchosen: store,
            }
            Checkbox {
                name: "Mute",
                checked: is_muted,
                onchange: move |checked| {
                    settings.write().is_muted = checked;
                    store.call(());
                },
            }
            if CAN_PLAY_IN_BACKGROUND {
                Checkbox {
                    name: "Keep playing in the background",
                    checked: plays_in_background,
                    onchange: move |checked| {
                        settings.write().plays_in_background = checked;
                        store.call(());
                    },
                }
            }
        }
    }
}

#[component]
fn Checkbox(name: &'static str, checked: bool, onchange: EventHandler<bool>) -> Element {
    rsx! {
        label { class: "settings-option",
            input {
                r#type: "checkbox",
                checked,
                onchange: move |event| onchange.call(event.checked()),
            }
            "{name}"
        }
    }
}

/// A slider from silent to loudest. `onchange` follows it as it moves, and `onchosen` comes once
/// the player lets go.
#[component]
fn Volume(
    id: &'static str,
    name: &'static str,
    percent: u8,
    onchange: EventHandler<u8>,
    onchosen: Callback,
) -> Element {
    rsx! {
        div { class: "settings-volume",
            label { r#for: id, "{name}" }
            input {
                id,
                r#type: "range",
                min: 0,
                max: 100,
                step: 5,
                value: "{percent}",
                "aria-valuetext": "{percent}%",
                oninput: move |event| {
                    if let Ok(percent) = event.value().parse() {
                        onchange.call(percent);
                    }
                },
                onchange: move |_| onchosen.call(()),
            }
            span { "aria-hidden": true, "{percent}%" }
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
                class: "small-button",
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
                            class: "small-button",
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
                            class: "small-button settings-replace",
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
