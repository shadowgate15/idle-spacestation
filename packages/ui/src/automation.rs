use dioxus::prelude::*;
use game::{Action, AutomationView, ResourceAmount, Service, ServiceCondition};

use crate::action_button::ActionButton;
use crate::focus::{focus, Mounted};
use crate::format;
use crate::game_state::use_game;

const AUTOMATION_CSS: Asset = asset!("/assets/styling/automation.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// Where a service comes in the order, in words, counting from 0.
const PLACES: [&str; 3] = ["first", "second", "last"];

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
            .map(|place| PLACES[place]),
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
    let mut was_open = use_signal(|| false);
    // An effect runs once the screen is updated. Until then nothing behind the dialog can have the
    // focus.
    use_effect(move || {
        let is_open = is_open();
        if *was_open.peek() && !is_open {
            focus(button.peek().clone());
        }
        was_open.set(is_open);
    });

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

        div {
            class: "automation-backdrop",
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    is_open.set(false);
                }
            },
            // Pressing on the backdrop would otherwise take the focus out of the dialog.
            onmousedown: move |event| event.prevent_default(),
            // Tab reaches these only on its way out of the dialog, and is sent round to the other end.
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(close_button()),
            }
            section {
                class: "automation",
                role: "dialog",
                "aria-modal": true,
                "aria-labelledby": "automation-title",
                tabindex: -1,
                onmounted: move |event| focus(Some(event.data())),
                onmousedown: move |event| event.stop_propagation(),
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
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(first_control()),
            }
        }
    }
}

/// What automation does and costs, before it is bought.
#[component]
fn Offer(
    cost: Vec<ResourceAmount>,
    missing: Vec<ResourceAmount>,
    starting_order: [Service; 3],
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
fn Order(order: [Service; 3]) -> Element {
    let game = use_game();
    let mut moves = use_signal(<[Moves; 3]>::default);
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
                        if let ServiceCondition::Online(operation) = &service_view.condition {
                            Staffing {
                                crew: operation.crew,
                                crew_needed: service_view.crew_needed,
                            }
                        }
                    }
                    div { class: "automation-moves",
                        button {
                            class: "automation-move",
                            r#type: "button",
                            "aria-label": "Move {service.name()} up, staffed {PLACES[place]} now",
                            "aria-disabled": game.check(Action::StaffEarlier { service }).is_err(),
                            onmounted: move |event| moves.write()[place].up = Some(event.data()),
                            onclick: move |_| {
                                if game.apply(Action::StaffEarlier { service }).is_ok() {
                                    focus(moves.read()[place - 1].up.clone());
                                }
                            },
                            Chevron { path: "M2 8 6 4l4 4" }
                        }
                        button {
                            class: "automation-move",
                            r#type: "button",
                            "aria-label": "Move {service.name()} down, staffed {PLACES[place]} now",
                            "aria-disabled": game.check(Action::StaffLater { service }).is_err(),
                            onmounted: move |event| moves.write()[place].down = Some(event.data()),
                            onclick: move |_| {
                                if game.apply(Action::StaffLater { service }).is_ok() {
                                    focus(moves.read()[place + 1].down.clone());
                                }
                            },
                            Chevron { path: "M2 4l4 4 4-4" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Chevron(path: &'static str) -> Element {
    rsx! {
        svg { "aria-hidden": true, view_box: "0 0 12 12",
            path { d: path }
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
