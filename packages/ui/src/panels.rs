//! What a compact screen shows one at a time, and the list the player picks from. A full screen
//! shows everything at once, so there the stylesheets ignore the choice and hide the list.

use dioxus::prelude::*;
use game::{Action, Cause, ConstructionView, Part, Service, ServiceCondition, Status, View};

use crate::format;
use crate::game_state::use_game;
use crate::service_block::describe;
use crate::status_line::{status_word, StatusSymbol};

const PANELS_CSS: Asset = asset!("/assets/styling/panels.css");

/// A part of the screen that takes turns with the others when space is short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Service(Service),
    /// The reactor and its power.
    Reactor,
    /// The station's name and settings, its crew and its log.
    Station,
}

/// The panel the player picked. Only the player changes it.
#[derive(Clone, Copy)]
pub struct ShownPanel(Signal<Panel>);

impl ShownPanel {
    /// Reading it subscribes the component to changes.
    pub fn is(&self, panel: Panel) -> bool {
        (self.0)() == panel
    }

    pub fn show(mut self, panel: Panel) {
        self.0.set(panel);
    }
}

/// Starts with the first service, and goes back to it if the player starts over and the shown
/// service is no longer there.
pub fn use_shown_panel_provider() -> ShownPanel {
    let game = use_game();
    let mut shown = use_signal(|| first_panel(&game.view()));
    use_effect(move || {
        if let Panel::Service(service) = shown() {
            let view = game.view();
            if view.service(service).is_none() {
                shown.set(first_panel(&view));
            }
        }
    });
    use_context_provider(|| ShownPanel(shown))
}

pub fn use_shown_panel() -> ShownPanel {
    use_context()
}

fn first_panel(view: &View) -> Panel {
    match view.services.first() {
        Some(first) => Panel::Service(first.service),
        None => Panel::Reactor,
    }
}

/// Every panel with how it is doing, and whether something in it can be bought now.
#[component]
pub fn PanelList() -> Element {
    let game = use_game();
    let view = game.view();
    let ready = |action, words| game.check(action).is_ok().then_some(words);
    let is_ready_to_launch = view
        .construction
        .as_ref()
        .is_some_and(ConstructionView::is_ready_to_launch);
    let reactor_status = if view.power.shortfall > 0.0 {
        Status::Strained
    } else {
        Status::Healthy
    };

    rsx! {
        document::Stylesheet { href: PANELS_CSS }

        nav { class: "panel-list", "aria-label": "Parts of the station",
            for service_view in view.services.iter() {
                match &service_view.condition {
                    ServiceCondition::Offered => rsx! {
                        PanelButton {
                            key: "{service_view.service.name()}",
                            panel: Panel::Service(service_view.service),
                            name: service_view.service.name(),
                            ready: ready(
                                Action::BringOnline {
                                    service: service_view.service,
                                },
                                "Bring online",
                            ),
                            "Offline"
                        }
                    },
                    ServiceCondition::Waiting => rsx! {
                        PanelButton {
                            key: "{service_view.service.name()}",
                            panel: Panel::Service(service_view.service),
                            name: service_view.service.name(),
                            ready: if is_ready_to_launch { Some("Launch") } else { ready(Action::StartStage, "Start stage") },
                            if is_ready_to_launch {
                                "Finished"
                            } else {
                                "Waiting"
                            }
                        }
                    },
                    ServiceCondition::ShutDown => rsx! {
                        PanelButton {
                            key: "{service_view.service.name()}",
                            panel: Panel::Service(service_view.service),
                            name: service_view.service.name(),
                            ready: None,
                            "Launched"
                        }
                    },
                    ServiceCondition::Online(operation) => rsx! {
                        PanelButton {
                            key: "{service_view.service.name()}",
                            panel: Panel::Service(service_view.service),
                            name: service_view.service.name(),
                            status: operation.status,
                            cause: operation.cause,
                            ready: ready(
                                Action::Upgrade {
                                    part: Part::Service(service_view.service),
                                },
                                "Upgrade",
                            ),
                            span { "{format::percent(operation.efficiency)}" }
                            span {
                                class: "panel-button-crew",
                                role: "img",
                                "aria-label": "{format::headcount(operation.crew)} of {format::headcount(service_view.crew_needed)} crew",
                                "{format::headcount(operation.crew)}/{format::headcount(service_view.crew_needed)}"
                            }
                        }
                    },
                }
            }
            PanelButton {
                panel: Panel::Reactor,
                name: "Reactor",
                status: reactor_status,
                ready: ready(
                    Action::Upgrade {
                        part: Part::Reactor,
                    },
                    "Upgrade",
                ),
                "{format::power(view.reactor.output)}"
            }
            PanelButton {
                panel: Panel::Station,
                name: "Station",
                ready: ready(Action::BuyAutomation, "Automate"),
                "Crew, log"
            }
        }
    }
}

/// Shows a panel. `ready` names what the player can do there now, if they can afford it, and `children` say how it is doing.
#[component]
fn PanelButton(
    panel: Panel,
    name: &'static str,
    #[props(default)] status: Option<Status>,
    #[props(default)] cause: Option<Cause>,
    ready: Option<&'static str>,
    children: Element,
) -> Element {
    let shown = use_shown_panel();

    rsx! {
        button {
            class: "panel-button",
            class: if status == Some(Status::BadlyShort) { "badly-short" },
            r#type: "button",
            "aria-current": shown.is(panel).then_some("true"),
            onclick: move |_| shown.show(panel),
            span { class: "panel-button-name", "{name}" }
            span { class: "panel-button-state",
                if let Some(status) = status {
                    StatusSymbol { status }
                    span { class: "visually-hidden",
                        "{status_word(status)}"
                        if cause.is_some() {
                            ", {describe(cause)}"
                        }
                    }
                }
                {children}
            }
            // Its space is kept while there is nothing to buy, so that nothing moves.
            span { class: "panel-button-ready",
                if let Some(ready) = ready {
                    span {
                        "{ready}"
                        // Pressing it only shows the panel.
                        span { class: "visually-hidden", " available" }
                    }
                }
            }
        }
    }
}

/// The numbers that every decision needs, for when the strip that holds them is out of view.
#[component]
pub fn KeyFigures() -> Element {
    let game = use_game();
    let view = game.view();
    let power = format::compare_power(view.power.generated, view.power.wanted);
    let is_short = view.power.shortfall > 0.0;

    rsx! {
        document::Stylesheet { href: PANELS_CSS }

        div {
            class: "key-figures",
            role: "group",
            "aria-label": "Key figures",
            div {
                p { "Materials" }
                p { class: "key-figure", "{format::amount(view.materials.stock)}" }
                p {
                    if view.materials.rate > 0.0 {
                        "+{format::rate(view.materials.rate)}"
                    } else {
                        "None made"
                    }
                }
            }
            div { class: if is_short { "short" },
                p { "Power" }
                p { class: "key-figure", "{power.gap}" }
                p {
                    if is_short {
                        "short"
                    } else {
                        "to spare"
                    }
                }
            }
            div {
                p { "Crew" }
                p { class: "key-figure", "{format::headcount(view.crew.unassigned)}" }
                p { "unassigned" }
            }
        }
    }
}
