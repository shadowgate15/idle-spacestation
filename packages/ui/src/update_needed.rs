use dioxus::prelude::*;

use crate::appearance::use_appearance;

const UPDATE_NEEDED_CSS: Asset = asset!("/assets/styling/update_needed.css");

/// Takes the place of the station when its save is from a newer version of the game. There is
/// nothing to play until the player updates, because a new station would only be in the way of the
/// one they have.
#[component]
pub fn UpdateNeeded() -> Element {
    let (appearance, _) = use_appearance();
    // A page is the latest version once it is loaded again, if its host doesn't let browsers keep
    // old ones.
    let how_to_update = if cfg!(target_arch = "wasm32") {
        "Reload this page to update me, and I will carry on from it."
    } else {
        "Update me, and I will carry on from it."
    };

    rsx! {
        document::Stylesheet { href: UPDATE_NEEDED_CSS }

        main { class: "update-needed", "data-appearance": appearance().name(),
            h1 { "My save is from a newer version of me." }
            p { "I can't read it yet, so I have left it exactly as it was. {how_to_update}" }
        }
    }
}
