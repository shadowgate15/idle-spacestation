use dioxus::prelude::*;
use game::{Action, PowerLimit, Service};

use crate::format;
use crate::game_state::use_game;

const POWER_CONTROL_CSS: Asset = asset!("/assets/styling/power_control.css");

/// Sets a service's power limit. The slider's track also shows how much of what the limit allows
/// the service is getting.
#[component]
pub fn PowerControl(service: Service, limit: PowerLimit, drawn: f64, needed: f64) -> Element {
    let game = use_game();
    let percent = limit.percent();
    let received = if needed > 0.0 { drawn / needed } else { 0.0 };

    rsx! {
        document::Stylesheet { href: POWER_CONTROL_CSS }

        div { class: "power-control",
            p {
                "Power "
                strong { "{format::power(drawn)} of {format::power(needed)}" }
            }
            input {
                class: "power-control-limit",
                r#type: "range",
                min: "0",
                max: "{PowerLimit::FULL.percent()}",
                step: "{PowerLimit::STEP_PERCENT}",
                value: "{percent}",
                style: "--received: {received}; --allowed: {limit.fraction()}",
                "aria-label": "Power limit for {service.name()}",
                "aria-valuetext": "{percent}%",
                oninput: move |event| {
                    if let Some(limit) = event
                        .value()
                        .parse()
                        .ok()
                        .and_then(PowerLimit::from_percent)
                    {
                        _ = game
                            .apply(Action::LimitPower {
                                service,
                                limit,
                            });
                    }
                },
            }
            p {
                "Limit "
                strong { "{percent}%" }
            }
        }
    }
}
