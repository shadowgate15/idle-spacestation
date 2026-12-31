use dioxus::prelude::*;

use crate::game_state::use_game;
use crate::notice::Notice;
use crate::panels::{use_shown_panel, Panel};
use crate::settings::Settings;

const HEADLINE_CSS: Asset = asset!("/assets/styling/headline.css");

/// What the station says about itself, beside its name.
#[component]
pub fn Headline() -> Element {
    let game = use_game();
    let view = game.view();
    let shown = use_shown_panel();

    rsx! {
        document::Stylesheet { href: HEADLINE_CSS }

        header { class: "headline",
            div { class: "headline-news",
                p { class: "headline-text", "{view.headline}" }
                Notice {}
            }
            div {
                class: "headline-station",
                class: if shown.is(Panel::Station) { "is-shown" },
                h1 { "{view.name}" }
                Settings {}
            }
        }
    }
}
