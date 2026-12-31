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

/// A service's fixed corner of the screen.
fn place(service: Service) -> &'static str {
    match service {
        Service::Cooling => "upper-left",
        Service::Fabrication => "lower-left",
        Service::LifeSupport => "upper-right",
        Service::Construction => "lower-right",
    }
}

fn purpose(service: Service) -> &'static str {
    match service {
        Service::Cooling => "Lets the reactor reach full output.",
        Service::Fabrication => "Makes Materials.",
        Service::LifeSupport => "Makes room for crew.",
        Service::Construction => "Builds a new station.",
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

/// The corner of the screen that a service has, with its name drawn as wide as it runs well.
/// `efficiency` is from 0 to 1.
#[component]
pub fn Block(service: Service, efficiency: f64, children: Element) -> Element {
    let shown = use_shown_panel();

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
            {children}
        }
    }
}

/// The name, state and controls of a service that keeps the station going. Construction has a
/// [`ConstructionBlock`](crate::construction_block::ConstructionBlock) instead. It shows nothing
/// until the service is offered.
#[component]
pub fn ServiceBlock(service: Service) -> Element {
    let game = use_game();
    let just_changed = use_signal(|| false);

    let view = game.view();
    let Some(service_view) = view.service(service) else {
        return rsx! {};
    };
    let power_needed = service_view.power_needed;
    let crew_needed = service_view.crew_needed;
    let operation = match &service_view.condition {
        ServiceCondition::Online(operation) => operation,
        ServiceCondition::Offered => {
            let needs = format!(
                "Needs {}, {} crew",
                format::power(power_needed),
                format::headcount(crew_needed)
            );
            return rsx! {
                Block { service, efficiency: 0.0,
                    Offer { service, needs, just_changed }
                }
            };
        }
        // Only construction ever is.
        ServiceCondition::Waiting | ServiceCondition::ShutDown => return rsx! {},
    };

    rsx! {
        Block { service, efficiency: operation.efficiency,
            Running {
                service,
                operation: operation.clone(),
                power_needed,
                crew_needed,
                level: "Level {format::amount(operation.level as f64)}",
                just_changed,
            }
            if let Some(upgrade) = &operation.upgrade {
                UpgradeButton { part: Part::Service(service), upgrade: upgrade.clone() }
            }
        }
    }
}

/// What a service is for and `needs`, and the button that brings it online. It sets `just_changed`
/// so that what takes the button's place can take the focus too.
#[component]
pub fn Offer(service: Service, needs: String, just_changed: Signal<bool>) -> Element {
    let game = use_game();

    rsx! {
        p { class: "service-offer", "Offline. {purpose(service)}" }
        ActionButton {
            onclick: move |_| {
                just_changed.set(game.apply(Action::BringOnline { service }).is_ok());
            },
            span { class: "action-button-line",
                span { "Bring {service.name()} online" }
                span { "Free" }
            }
            span { class: "action-button-line",
                span { "{needs}" }
            }
        }
    }
}

/// How a service with work to do is running, and its crew and power controls. They take the focus
/// if the service has `just_changed`.
#[component]
pub fn Running(
    service: Service,
    operation: Operation,
    /// In kW, to run fully.
    power_needed: f64,
    /// Headcount, to run fully.
    crew_needed: u64,
    /// How far it has come, in words.
    level: String,
    just_changed: Signal<bool>,
    /// Called when one of the controls gets the focus.
    #[props(default)]
    oncontrolfocus: EventHandler,
) -> Element {
    let place = place_in_order(&use_game().view().automation, service);
    // While automation places the crew there are no buttons for that to focus.
    let autofocus_power = place.is_some().then_some(just_changed);

    rsx! {
        div { class: "service-state",
            StatusLine { status: operation.status,
                "{format::percent(operation.efficiency)}: {describe(operation.cause)}"
            }
            span { class: "service-level", "{level}" }
        }
        div {
            class: "service-needs",
            onfocusin: move |_| oncontrolfocus.call(()),
            CrewControl {
                service,
                crew: operation.crew,
                crew_needed,
                place,
                autofocus: just_changed,
            }
            PowerControl {
                service,
                limit: operation.power_limit,
                drawn: operation.power_drawn,
                needed: power_needed,
                autofocus: autofocus_power,
            }
        }
    }
}
