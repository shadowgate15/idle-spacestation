use std::collections::BTreeMap;

use dioxus::prelude::*;
use game::{Action, AutomationView, ResourceAmount, Service, ServiceCondition};

use crate::action_button::ActionButton;
use crate::dialog::Dialog;
use crate::focus::{focus, use_focus_after, Mounted};
use crate::format;
use crate::game_state::use_game;

const AUTOMATION_CSS: Asset = asset!("/assets/styling/automation.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Where a service comes in an order of `count`, in words. `place` counts from 0.
fn place_name(place: usize, count: usize) -> &'static str {
    match place {
        _ if place + 1 == count => "last",
        0 => "first",
        1 => "second",
        _ => "third",
    }
}

/// Whether the automation dialog is open. The button that opens it and the dialog are in
/// different parts of the screen.
#[derive(Clone, Copy)]
pub struct AutomationDialog {
    is_open: Signal<bool>,
}

impl AutomationDialog {
    /// Reading it subscribes the component to changes.
    pub fn is_open(&self) -> bool {
        (self.is_open)()
    }
}

pub fn use_automation_dialog_provider() -> AutomationDialog {
    let is_open = use_signal(|| false);
    use_context_provider(|| AutomationDialog { is_open })
}

/// When a service is staffed while automation is on, in words, or `None` while the player places
/// the crew.
pub fn place_in_order(
    automation: &Option<AutomationView>,
    service: Service,
) -> Option<&'static str> {
    match automation {
        Some(AutomationView::Bought { is_on: true, order }) => order
            .iter()
            .position(|&placed| placed == service)
            .map(|place| place_name(place, order.len())),
        _ => None,
    }
}

/// Opens the dialog, and says what automation costs until it is bought. It shows nothing until
/// automation is offered.
#[component]
pub fn AutomationButton() -> Element {
    let game = use_game();
    let mut is_open = use_context::<AutomationDialog>().is_open;
    let mut button = use_signal(|| Mounted::None);
    use_focus_after(is_open.into(), button);

    let view = game.view();
    let Some(automation) = &view.automation else {
        return rsx! {};
    };

    rsx! {
        document::Stylesheet { href: AUTOMATION_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        button {
            class: "small-button automation-open",
            r#type: "button",
            "aria-haspopup": "dialog",
            onmounted: move |event| button.set(Some(event.data())),
            onclick: move |_| is_open.set(true),
            match automation {
                AutomationView::Offered { cost, .. } => rsx! { "Automate: {format::cost(cost)}" },
                AutomationView::Bought { .. } => rsx! { "Configure automation" },
            }
        }
    }
}

/// The dialog in which automation is bought, switched and given its order. Nothing behind it can
/// be used while it is open, but the station keeps running.
#[component]
pub fn Automation() -> Element {
    let game = use_game();
    let mut is_open = use_context::<AutomationDialog>().is_open;
    let mut first_control = use_signal(|| Mounted::None);
    let mut close_button = use_signal(|| Mounted::None);
    let mut just_bought = use_signal(|| false);

    if !is_open() {
        return rsx! {};
    }
    let view = game.view();
    let Some(automation) = view.automation.clone() else {
        return rsx! {};
    };

    rsx! {
        document::Stylesheet { href: AUTOMATION_CSS }
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        Dialog {
            labelled_by: "automation-title",
            first_control,
            last_control: close_button,
            onclose: move |_| is_open.set(false),
            match automation {
                AutomationView::Offered { cost, missing, starting_order } => rsx! {
                    Offer {
                        cost,
                        missing,
                        starting_order,
                        onmounted: move |element| first_control.set(element),
                        onbought: move |_| just_bought.set(true),
                    }
                },
                AutomationView::Bought { is_on, order } => rsx! {
                    div { class: "automation-head",
                        h2 { id: "automation-title", "Crew placement" }
                        button {
                            class: "automation-switch",
                            r#type: "button",
                            role: "switch",
                            "aria-checked": is_on,
                            "aria-label": "Automate crew placement",
                            onmounted: move |event| {
                                first_control.set(Some(event.data()));
                                // The button that bought it had the focus, and has gone.
                                if just_bought.replace(false) {
                                    focus(Some(event.data()));
                                }
                            },
                            onclick: move |_| {
                                _ = game
                                    .apply(Action::SwitchAutomation {
                                        is_on: !is_on,
                                    });
                            },
                            "Automate"
                            span { class: "automation-switch-track" }
                            span { class: "automation-switch-word",
                                if is_on {
                                    "On"
                                } else {
                                    "Off"
                                }
                            }
                        }
                    }
                    p { class: "automation-lead",
                        if is_on {
                            "Each service is fully staffed before the next one gets anyone."
                        } else {
                            "Everyone stays where they are. The order applies when this is on."
                        }
                    }
                    Order { order }
                },
            }
            div { class: "automation-foot",
                span {
                    if view.crew.unassigned > 0 {
                        "{format::headcount(view.crew.unassigned)} unassigned"
                    } else {
                        "None unassigned"
                    }
                }
                button {
                    class: "small-button",
                    r#type: "button",
                    onmounted: move |event| close_button.set(Some(event.data())),
                    onclick: move |_| is_open.set(false),
                    "Close"
                }
            }
        }
    }
}

/// What automation does and costs, before it is bought.
#[component]
fn Offer(
    cost: Vec<ResourceAmount>,
    missing: Vec<ResourceAmount>,
    starting_order: Vec<Service>,
    onmounted: EventHandler<Mounted>,
    onbought: EventHandler,
) -> Element {
    let game = use_game();

    rsx! {
        h2 { id: "automation-title", "Automate crew placement" }
        p { class: "automation-lead",
            "Each service is fully staffed before the next one gets anyone. Crew move between services when they need to."
        }
        p { "Starting order:" }
        ol { class: "automation-starting-order",
            for (index, service) in starting_order.into_iter().enumerate() {
                li { key: "{index}",
                    strong { "{index + 1}" }
                    "{service.name()}"
                }
            }
        }
        ActionButton {
            disabled: !missing.is_empty(),
            onmounted: move |event: MountedEvent| onmounted.call(Some(event.data())),
            onclick: move |_| {
                // A refusal needs no message: the button already says what is missing.
                if game.apply(Action::BuyAutomation).is_ok() {
                    onbought.call(());
                }
            },
            span { class: "action-button-line",
                span { "Automate crew placement" }
                span { "{format::cost(&cost)}" }
            }
            span { class: "action-button-line",
                span { "Bought once. Set the order at any time." }
                strong { "{format::affordability(&missing)}" }
            }
        }
    }
}

/// The buttons that move the service in one place of the order.
#[derive(Clone, Default)]
struct Moves {
    up: Mounted,
    down: Mounted,
}

/// The services in the order they are staffed, each with its crew and buttons to move it.
#[component]
fn Order(order: Vec<Service>) -> Element {
    let game = use_game();
    let mut moves = use_signal(BTreeMap::<usize, Moves>::new);
    let count = order.len();
    let view = game.view();

    rsx! {
        ol { class: "automation-order",
            // Keyed by place, so that moving a service doesn't move the buttons and lose the focus.
            // The focus is moved with the service instead.
            for (place, service) in order.into_iter().enumerate() {
                li { key: "{place}",
                    span { class: "automation-place", "{place + 1}" }
                    span { class: "automation-service", "{service.name()}" }
                    if let Some(service_view) = view.service(service) {
                        match &service_view.condition {
                            ServiceCondition::Online(operation) => rsx! {
                                Staffing { crew: operation.crew, crew_needed: service_view.crew_needed }
                            },
                            ServiceCondition::Waiting => rsx! {
                                p { "Needs nobody now" }
                            },
                            // Neither has a place in the order.
                            ServiceCondition::Offered | ServiceCondition::ShutDown => rsx! {},
                        }
                    }
                    div { class: "automation-moves",
                        MoveButton {
                            action: Action::StaffEarlier { service },
                            label: "Move {service.name()} up, staffed {place_name(place, count)} now",
                            icon: "M2 8 6 4l4 4",
                            onmounted: move |element| moves.write().entry(place).or_default().up = element,
                            onmoved: move |_| focus(moves.read()[&(place - 1)].up.clone()),
                        }
                        MoveButton {
                            action: Action::StaffLater { service },
                            label: "Move {service.name()} down, staffed {place_name(place, count)} now",
                            icon: "M2 4l4 4 4-4",
                            onmounted: move |element| moves.write().entry(place).or_default().down = element,
                            onmoved: move |_| focus(moves.read()[&(place + 1)].down.clone()),
                        }
                    }
                }
            }
        }
    }
}

/// Moves a service one place in the order. `icon` is the path of its arrow.
#[component]
fn MoveButton(
    action: Action<'static>,
    label: String,
    icon: &'static str,
    onmounted: EventHandler<Mounted>,
    onmoved: EventHandler,
) -> Element {
    let game = use_game();

    rsx! {
        button {
            class: "automation-move",
            r#type: "button",
            "aria-label": label,
            "aria-disabled": game.check(action).is_err(),
            onmounted: move |event| onmounted.call(Some(event.data())),
            onclick: move |_| {
                if game.apply(action).is_ok() {
                    onmoved.call(());
                }
            },
            svg { "aria-hidden": true, view_box: "0 0 12 12",
                path { d: icon }
            }
        }
    }
}

/// A service's crew against what it needs.
#[component]
fn Staffing(crew: u64, crew_needed: u64) -> Element {
    let short = crew_needed - crew;

    rsx! {
        p {
            "{format::headcount(crew)} of {format::headcount(crew_needed)} crew"
            if short > 0 {
                ", "
                strong { "{format::headcount(short)} short" }
            }
        }
    }
}
