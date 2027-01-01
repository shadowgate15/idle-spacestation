use dioxus::prelude::*;
use game::Absence;

use crate::dialog::{CloseButton, Dialog};
use crate::format;

const ABSENCE_CSS: Asset = asset!("/assets/styling/absence.css");

/// Tells a returning player what the station did while they were away, until they close it.
#[component]
pub fn AbsenceDialog(absence: Absence) -> Element {
    rsx! {
        document::Stylesheet { href: ABSENCE_CSS }

        Dialog { labelled_by: "absence-title",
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
            CloseButton { "Continue" }
        }
    }
}
