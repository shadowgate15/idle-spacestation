use dioxus::prelude::*;

mod crew;
mod log;
mod materials;
mod power;
mod reactor;

use crew::Crew;
use log::Log;
use materials::Materials;
use power::Power;
use reactor::Reactor;

const STRIP_CSS: Asset = asset!("/assets/styling/strip.css");

/// The strip along the bottom of the screen. `strip.css` holds the columns and the text styles
/// its sections share.
#[component]
pub fn Strip() -> Element {
    rsx! {
        document::Stylesheet { href: STRIP_CSS }

        footer { class: "strip",
            Reactor {}
            Power {}
            Crew {}
            Materials {}
            Log {}
        }
    }
}
