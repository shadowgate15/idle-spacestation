use dioxus::prelude::*;

use crate::game_state::use_game;

const NOTICE_CSS: Asset = asset!("/assets/styling/notice.css");

/// Something the player needs to know about their save. It stays until they dismiss it, without
/// getting in the way of play.
#[component]
pub fn Notice() -> Element {
    let game = use_game();

    rsx! {
        document::Stylesheet { href: NOTICE_CSS }

        if let Some(notice) = game.notice() {
            div { class: "notice", role: "status",
                p { "{notice}" }
                button {
                    class: "notice-dismiss",
                    r#type: "button",
                    onclick: move |_| game.dismiss_notice(),
                    "Dismiss"
                }
            }
        }
    }
}
