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

use crate::panels::{use_shown_panel, Panel};

const STRIP_CSS: Asset = asset!("/assets/styling/strip.css");

/// The strip along the bottom of the screen. `strip.css` holds the columns and the text styles
/// its sections share.
#[component]
pub fn Strip() -> Element {
    let shown = use_shown_panel();

    rsx! {
        document::Stylesheet { href: STRIP_CSS }

        footer {
            class: "strip",
            class: if shown.is(Panel::Reactor) { "shows-reactor" },
            class: if shown.is(Panel::Station) { "shows-station" },
            Reactor {}
            Power {}
            Crew {}
            Materials {}
            Log {}
        }
    }
}
