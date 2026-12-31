use dioxus::prelude::*;

use crate::dialog::Dialog;
use crate::focus::Mounted;
use crate::format;
use crate::game_state::use_game;

const ABSENCE_CSS: Asset = asset!("/assets/styling/absence.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Tells a returning player what the station did while they were away, until they close it.
#[component]
pub fn AbsenceDialog() -> Element {
    let game = use_game();
    let mut close_button = use_signal(|| Mounted::None);

    let Some(absence) = game.absence() else {
        return rsx! {};
    };

    rsx! {
        document::Stylesheet { href: ABSENCE_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        Dialog {
            labelled_by: "absence-title",
            first_control: close_button,
            last_control: close_button,
            onclose: move |_| game.dismiss_absence(),
            h2 { id: "absence-title", "You were gone {format::time_away(absence.lasted)}" }
            p { class: "absence-remark", "{absence.remark()}" }
            ul { class: "absence-gains",
                li {
                    strong { "+{format::amount(absence.materials_made)}" }
                    "Materials"
                }
                if absence.crew_arrived > 0 {
                    li {
                        strong { "+{format::headcount(absence.crew_arrived)}" }
                        "crew"
                    }
                }
                if let Some(stage) = absence.stage_finished {
                    li {
                        strong { "{stage.name()}" }
                        // The station has parts of its own with these names.
                        "stage finished"
                    }
                }
            }
            button {
                class: "small-button",
                r#type: "button",
                onmounted: move |event| close_button.set(Some(event.data())),
                onclick: move |_| game.dismiss_absence(),
                "Continue"
            }
        }
    }
}
