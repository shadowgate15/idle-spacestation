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
                p {
                    "{format::power(view.power.generated)} generated, {format::power(view.power.wanted)} wanted"
                }
                if view.power.shortfall > 0.0 {
                    p {
                        strong { "{format::power_short(view.power.shortfall)} short" }
                    }
                } else {
                    p { "{format::power(view.power.spare)} to spare" }
                }
            } else {
                p { "{format::power(view.power.generated)} generated, none wanted" }
                p { "{format::power(view.power.spare)} to spare" }
            }
            UpgradeButton { part: Part::Reactor, upgrade: view.reactor.upgrade.clone() }
        }
    }
}
