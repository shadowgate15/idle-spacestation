use dioxus::prelude::*;
use game::Part;

use crate::format;
use crate::game_state::use_game;
use crate::upgrade_button::UpgradeButton;

/// Power generated against power wanted, and the reactor upgrade that would provide more.
#[component]
pub fn Power() -> Element {
    let game = use_game();
    let view = game.view();

    rsx! {
        section {
            h3 { class: "strip-title", "Power" }
            if view.power.wanted > 0.0 {
                p { "{format::power(view.power.wanted)} wanted" }
            } else {
                p { "Nothing is asking for power" }
            }
            UpgradeButton { part: Part::Reactor, upgrade: view.reactor.upgrade.clone() }
        }
    }
}
