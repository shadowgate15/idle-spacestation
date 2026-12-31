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
    let shown = format::compare_power(view.power.generated, view.power.wanted);

    rsx! {
        section { class: "strip-power",
            h3 { class: "strip-title", "Power" }
            if view.power.wanted > 0.0 {
                p { "{shown.generated} generated, {shown.wanted} wanted" }
                if view.power.shortfall > 0.0 {
                    p {
                        strong { "{shown.gap} short" }
                    }
                } else {
                    p { "{shown.gap} to spare" }
                }
            } else {
                p { "{shown.generated} generated, none wanted" }
                p { "{shown.gap} to spare" }
            }
            UpgradeButton { part: Part::Reactor, upgrade: view.reactor.upgrade.clone() }
        }
    }
}
