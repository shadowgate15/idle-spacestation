use dioxus::prelude::*;
use game::{Action, Cause, Operation, Part, Service, ServiceCondition};

use crate::action_button::ActionButton;
use crate::automation::place_in_order;
use crate::crew_control::CrewControl;
use crate::format;
use crate::game_state::use_game;
use crate::panels::{use_shown_panel, Panel};
use crate::power_control::PowerControl;
use crate::status_line::StatusLine;
use crate::upgrade_button::UpgradeButton;

const SERVICE_BLOCK_CSS: Asset = asset!("/assets/styling/service_block.css");

/// How wide a service's name is drawn at no efficiency and at full efficiency, in percent of the
/// font's normal width.
const NARROWEST_NAME: f64 = 58.0;
const WIDEST_NAME: f64 = 126.0;

/// A service's fixed corner of the screen. The lower right is kept free for a fourth service.
fn place(service: Service) -> &'static str {
    match service {
        Service::Cooling => "upper-left",
        Service::Fabrication => "lower-left",
        Service::LifeSupport => "upper-right",
    }
}

fn purpose(service: Service) -> &'static str {
    match service {
        Service::Cooling => "Lets the reactor reach full output.",
        Service::Fabrication => "Makes Materials.",
        Service::LifeSupport => "Makes room for crew.",
    }
}

/// Short enough to stay on one line beside the status and the level.
pub(crate) fn describe(cause: Option<Cause>) -> &'static str {
    match cause {
        None => "all needs met",
        Some(Cause::Power) => "needs power",
        Some(Cause::PowerLimit) => "held by your limit",
        Some(Cause::Crew) => "needs crew",
        Some(Cause::Room) => "crew need room",
        Some(Cause::PowerAndCrew) => "needs power, crew",
        Some(Cause::PowerAndRoom) => "needs power, room",
        Some(Cause::PowerLimitAndCrew) => "limited, needs crew",
        Some(Cause::PowerLimitAndRoom) => "limited, needs room",
    }
}

/// One service's name, state and controls. It shows nothing until the service is offered.
#[component]
pub fn ServiceBlock(service: Service) -> Element {
    let game = use_game();
    let shown = use_shown_panel();
    let mut just_brought_online = use_signal(|| false);

    let view = game.view();
    let Some(service_view) = view.service(service) else {
        return rsx! {};
    };
    let power_needed = format::power(service_view.power_needed);
    let crew_needed = service_view.crew_needed;
    let efficiency = match &service_view.condition {
        ServiceCondition::Offered => 0.0,
        ServiceCondition::Online(operation) => operation.efficiency,
    };

    rsx! {
        document::Stylesheet { href: SERVICE_BLOCK_CSS }

        section {
            class: "service-block {place(service)}",
            class: if shown.is(Panel::Service(service)) { "is-shown" },
            h2 {
                class: "service-name",
                font_stretch: "{NARROWEST_NAME + efficiency * (WIDEST_NAME - NARROWEST_NAME):.1}%",
                "{service.name()}"
            }
            match &service_view.condition {
                ServiceCondition::Offered => rsx! {
                    p { class: "service-offer", "Offline. {purpose(service)}" }
                    ActionButton {
                        onclick: move |_| {
                            just_brought_online.set(game.apply(Action::BringOnline { service }).is_ok());
                        },
                        span { class: "action-button-line",
                            span { "Bring {service.name()} online" }
                            span { "Free" }
                        }
                        span { class: "action-button-line",
                            span { "Needs {power_needed}, {format::headcount(crew_needed)} crew" }
                        }
                    }
                },
                ServiceCondition::Online(
                    Operation {
                        level,
                        crew,
                        power_limit,
                        power_drawn,
                        efficiency,
                        cause,
                        status,
                        upgrade,
                    },
                ) => {
                    rsx! {
                        div { class: "service-state",
                            StatusLine { status: *status, "{format::percent(*efficiency)}: {describe(*cause)}" }
                            span { class: "service-level", "Level {format::amount(*level as f64)}" }
                        }
                        div { class: "service-needs",
                            CrewControl {
                                service,
                                crew: *crew,
                                crew_needed,
                                place: place_in_order(&view.automation, service),
                                autofocus: just_brought_online,
                            }
                            PowerControl {
                                service,
                                limit: *power_limit,
                                drawn: *power_drawn,
                                needed: service_view.power_needed,
                            }
                        }
                        UpgradeButton { part: Part::Service(service), upgrade: upgrade.clone() }
                    }
                }
            }
        }
    }
}
