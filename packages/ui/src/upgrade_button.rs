use dioxus::prelude::*;
use game::{Action, AddedNeeds, Gain, Part, UpgradeView};

use crate::action_button::ActionButton;
use crate::format;
use crate::game_state::use_game;

/// Each line says how much more of one thing the part can do when it runs fully, or how much more
/// the reactor would give now. It is worded as an increase, so that it can't be read as the new total.
fn describe_gain(gain: &Gain) -> Vec<String> {
    match gain {
        Gain::Reactor {
            capacity,
            minimum_output: _,
            usable,
        } => vec![
            format!("Adds {} of capacity", format::power(*capacity)),
            if usable < capacity {
                format!(
                    "Without more cooling, gives {} more",
                    format::power(*usable)
                )
            } else {
                "Cooling can keep up with it".to_string()
            },
        ],
        Gain::Fabrication { rate } => vec![format!("Makes up to {} more", format::rate(*rate))],
        Gain::Cooling { capacity } => {
            vec![format!(
                "Adds up to {} of cooling",
                format::power(*capacity)
            )]
        }
        Gain::LifeSupport { room } => vec![format!(
            "Adds room for up to {} crew",
            format::amount(*room)
        )],
    }
}

fn describe_needs(needs: &AddedNeeds) -> String {
    let mut parts = Vec::new();
    if needs.power > 0.0 {
        parts.push(format!("+{}", format::power(needs.power)));
    }
    if needs.crew > 0 {
        parts.push(format!("+{} crew", format::headcount(needs.crew)));
    }
    if needs.cooling > 0.0 {
        parts.push(format!("+{} of cooling", format::power(needs.cooling)));
    }
    format!("Needs {}", parts.join(", "))
}

/// Buys a part's next upgrade, and shows what it costs, gains and needs.
#[component]
pub fn UpgradeButton(part: Part, upgrade: UpgradeView) -> Element {
    let game = use_game();
    let action = Action::Upgrade { part };
    let name = match part {
        Part::Reactor => "the reactor",
        Part::Service(service) => service.name(),
    };

    rsx! {
        ActionButton {
            disabled: game.check(action).is_err(),
            onclick: move |_| {
                // A refusal needs no message: the button already says what is missing.
                _ = game.apply(action);
            },
            span { class: "action-button-line",
                span {
                    "Upgrade"
                    // The heading above names the part too.
                    span { class: "spare-words", " {name}" }
                }
                span { "{format::cost(&upgrade.cost)}" }
            }
            for (index, gain) in describe_gain(&upgrade.gain).into_iter().enumerate() {
                span { key: "{index}", class: "action-button-line",
                    span { "{gain}" }
                    if index == 0 {
                        strong { "{format::affordability(&upgrade.missing)}" }
                    }
                }
            }
            span { class: "action-button-line",
                span { "{describe_needs(&upgrade.added_needs)}" }
            }
        }
    }
}
