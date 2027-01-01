//! Taking the station to another device as text: copying it here, and pasting it there.

use dioxus::prelude::*;
use game::View;
use session::{CopiedStation, CopiedStationError};

use crate::focus::{focus, focus_at_top, Mounted};
use crate::format;
use crate::game_state::use_game;

const COPIED_STATION_CSS: Asset = asset!("/assets/styling/copied_station.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Copies the station, or puts a copied one in its place. `onreplaced` comes after that.
#[component]
pub fn AnotherDevice(onreplaced: EventHandler) -> Element {
    let mut copied = use_signal(|| None::<Copied>);
    let mut pasting = use_signal(|| false);
    let mut paste_button = use_signal(|| Mounted::None);

    rsx! {
        document::Stylesheet { href: COPIED_STATION_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        div { role: "group", "aria-labelledby": "another-device",
            p { id: "another-device", class: "settings-title", "Another device" }
            div { class: "settings-row",
                CopyButton {
                    onpress: move |_| {
                        pasting.set(false);
                        copied.set(None);
                    },
                    oncopied: move |outcome| {
                        // The browser may ask the player first, who may have moved on by then.
                        if !pasting() {
                            copied.set(Some(outcome));
                        }
                    },
                }
                button {
                    class: "small-button",
                    r#type: "button",
                    "aria-expanded": pasting(),
                    onmounted: move |event| paste_button.set(Some(event.data())),
                    onclick: move |_| {
                        copied.set(None);
                        pasting.toggle();
                    },
                    "Paste station"
                }
            }
            p { class: "settings-outcome", role: "status",
                match copied() {
                    None => rsx! {},
                    Some(Copied::ToClipboard) => rsx! { "Copied as text. Paste it into my settings on the other device." },
                    Some(Copied::ByHand(_)) => rsx! { "I can't reach the clipboard. Copy all of this text yourself." },
                }
            }
            if let Some(Copied::ByHand(text)) = copied() {
                TextToCopy { text }
            }
            if pasting() {
                Paste {
                    onkept: move |_| {
                        pasting.set(false);
                        focus(paste_button());
                    },
                    onreplaced,
                }
            }
        }
    }
}

/// Where the copied station went.
#[derive(Clone, Debug, PartialEq)]
enum Copied {
    ToClipboard,
    /// The clipboard is out of reach, so the player copies this text.
    ByHand(String),
}

#[component]
fn CopyButton(onpress: EventHandler, oncopied: EventHandler<Copied>) -> Element {
    let game = use_game();

    rsx! {
        button {
            class: "small-button",
            r#type: "button",
            onclick: move |_| {
                onpress.call(());
                let text = game.copy_station();
                // Started before the press is over, because browsers allow it only during one.
                let copying = document::eval(&copy_script(&text));
                async move {
                    let is_copied = copying.join().await.unwrap_or(false);
                    oncopied
                        .call(
                            if is_copied { Copied::ToClipboard } else { Copied::ByHand(text) },
                        );
                }
            },
            "Copy station"
        }
    }
}

/// Puts the text on the clipboard, and returns whether it did.
fn copy_script(text: &str) -> String {
    let text = serde_json::to_string(text).expect("text can always be written");
    format!("const text = {text};\n{}", include_str!("copy.js"))
}

/// The copied station, for the player to copy by hand.
#[component]
fn TextToCopy(text: String) -> Element {
    rsx! {
        textarea {
            id: "text-to-copy",
            class: "copied-station-text",
            "aria-label": "Copied station",
            rows: 3,
            readonly: true,
            onmounted: move |event| focus_at_top(event.data()),
            onfocus: move |_| {
                document::eval("document.getElementById('text-to-copy').select();");
            },
            value: "{text}",
        }
    }
}

/// Takes the text of a copied station. Once it can be used, asks whether to put it in place.
#[component]
fn Paste(onkept: EventHandler, onreplaced: EventHandler) -> Element {
    let game = use_game();
    let mut read = use_signal(|| None::<Result<CopiedStation, CopiedStationError>>);

    if let Some(Ok(station)) = read() {
        return rsx! {
            Replace { station, onkept, onreplaced }
        };
    }
    rsx! {
        div { class: "copied-station-paste",
            label { r#for: "pasted-station",
                "Paste a copied station here. I'll say what it is before I replace anything."
            }
            textarea {
                id: "pasted-station",
                class: "copied-station-text",
                rows: 2,
                autocomplete: "off",
                autocapitalize: "off",
                spellcheck: false,
                "aria-describedby": "pasted-station-problem",
                onmounted: move |event| focus_at_top(event.data()),
                oninput: move |event| {
                    let text = event.value();
                    let is_blank = text.trim().is_empty();
                    read.set((!is_blank).then(|| game.read_copied(&text)));
                },
            }
            p {
                id: "pasted-station-problem",
                class: "settings-outcome",
                role: "status",
                if let Some(Err(problem)) = read() {
                    "{problem}"
                }
            }
        }
    }
}

/// Shows the copied station beside the one it would replace, and replaces it once the player has
/// confirmed it.
#[component]
fn Replace(station: CopiedStation, onkept: EventHandler, onreplaced: EventHandler) -> Element {
    let game = use_game();
    let copied = station.view();
    let copied_when = match station.copied_for().as_secs() {
        0..60 => "just now".to_string(),
        _ => format!("{} ago", format::time_away(station.copied_for())),
    };

    rsx! {
        div {
            class: "settings-confirm copied-station-replace",
            role: "group",
            "aria-labelledby": "replace-question",
            div { id: "replace-question",
                p { "Replace my station with the copied one? It can't be brought back." }
                dl { class: "copied-station-choice",
                    dt { "Copied {copied_when}" }
                    dd {
                        Summary { of: copied }
                    }
                    dt { "Mine now" }
                    dd {
                        Summary { of: game.view().clone() }
                    }
                }
            }
            div { class: "settings-row",
                // The safe answer has the focus, so a stray key press loses nothing. It also puts
                // away a phone's keyboard, which would cover the question.
                button {
                    class: "small-button",
                    r#type: "button",
                    "aria-describedby": "replace-question",
                    onmounted: move |event| focus(Some(event.data())),
                    onclick: move |_| onkept.call(()),
                    "Keep mine"
                }
                button {
                    class: "small-button settings-replace",
                    r#type: "button",
                    onclick: move |_| {
                        game.replace_station(station.clone());
                        onreplaced.call(());
                    },
                    "Replace it"
                }
            }
        }
    }
}

/// Enough to tell two stations apart, even two of the same name.
#[component]
fn Summary(of: View) -> Element {
    let crew = format::headcount(of.crew.headcount);
    let materials = format::amount(of.materials.stock);

    rsx! {
        strong { "{of.name}" }
        " with {crew} crew and {materials} Materials"
    }
}
