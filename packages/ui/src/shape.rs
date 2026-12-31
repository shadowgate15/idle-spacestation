use std::f64::consts::PI;

use dioxus::prelude::*;
use game::{BalanceView, Service, ServiceCondition, Status, View};

use crate::format;
use crate::game_state::use_game;
use crate::panels::{use_shown_panel, Panel};
use crate::service_block::describe;
use crate::status_line::{status_word, StatusSymbol};

const SHAPE_CSS: Asset = asset!("/assets/styling/shape.css");

/// The radius that the largest ring is taken to have until it is measured, in pixels.
const UNMEASURED_RADIUS: f64 = 200.0;

/// The ring's size by how many services are online, as a fraction of the largest.
const RING_SIZES: [f64; 5] = [0.6, 0.78, 0.88, 0.95, 1.0];
/// With nothing online, the dot's radius as a fraction of the ring's.
const DOT: f64 = 0.2;
/// How far from the center the deepest dent stops, as a fraction of the ring's radius.
const DEEPEST_DENT: f64 = 0.45;
/// How far a dent reaches to either side of its service's direction, in degrees. Services are 90
/// degrees apart, so each has its full depth in its own direction only.
const DENT_REACH: f64 = 90.0;

/// With less space than this around the center, in pixels, a label that doesn't fit beside its part
/// of the ring is cut down to the service's name.
const TIGHT_SPACE: f64 = 140.0;
/// The status of the balance is left out of a shape whose narrowest radius is less than this, in
/// pixels, because it would stick out.
const NARROWEST_FOR_STATUS: f64 = 50.0;
/// How wide a character of a label is on average, in pixels.
const LABEL_CHARACTER: f64 = 7.3;

/// Enough points for the outline to look like a curve. The number never changes, because CSS can
/// only ease between outlines that have the same number.
const OUTLINE_POINTS: u32 = 120;
/// The space between the shape and the rays, in pixels.
const RAY_GAP: f64 = 6.0;
/// In pixels.
const CONTOUR_WIDTH: f64 = 1.2;
const CONTOURS: u32 = 4;

/// The symbol of a service that is badly short, as text that can follow the ring. The last
/// character asks for a plain symbol rather than a colored emoji.
const BADLY_SHORT_SYMBOL: &str = "\u{26A0}\u{FE0E}";

/// The direction each service owns, which is that of its block. In degrees clockwise from the
/// right.
fn direction(service: Service) -> f64 {
    match service {
        Service::Cooling => -135.0,
        Service::Fabrication => 135.0,
        Service::LifeSupport => -45.0,
        Service::Construction => 45.0,
    }
}

/// The quarter of the shape's square that lies in a service's direction, as a place in a grid.
fn quarter(service: Service) -> String {
    let direction = direction(service);
    let row = if direction < 0.0 { 1 } else { 2 };
    let column = if direction.abs() > 90.0 { 1 } else { 2 };
    format!("grid-area: {row} / {column}")
}

/// The station's balance as a shape in the central area: a full circle when every online service
/// has all it needs, dented toward those that don't. With nothing online it is a small dot.
///
/// CSS does all the easing and drifting, so a station that isn't changing costs no work here.
#[component]
pub fn Shape() -> Element {
    let game = use_game();
    let shown = use_shown_panel();
    // The view changes several times a second, but rarely in a way that shows here.
    let figure = use_memo(move || Figure::of(&game.view()));
    let mut ring_space = use_signal(|| UNMEASURED_RADIUS);

    let figure = figure.read();
    let space = ring_space();
    let size = figure.ring_size();

    rsx! {
        document::Stylesheet { href: SHAPE_CSS }

        div { class: "shape", role: "img", "aria-label": figure.description(),
            div {
                class: "shape-figure",
                style: "--ring: {size}; --narrowest: {figure.narrowest()}; {figure.outlines()}",
                onresize: move |event| {
                    if let Ok(size) = event.get_content_box_size() {
                        // It has no size while the screen is too narrow to show it.
                        if size.width > 0.0 {
                            ring_space.set(size.width / 2.0);
                        }
                    }
                },

                // Whole rays lie beneath the shape, so a dent uncovers as much of them as it is deep.
                svg { view_box: "-1 -1 2 2",
                    for (service, running) in figure.online() {
                        g {
                            key: "{service.name()}",
                            class: "shape-rays",
                            class: if running.status == Status::BadlyShort { "badly-short" },
                            for (x, y) in ray_ends(service) {
                                line { x2: "{x}", y2: "{y}" }
                            }
                        }
                    }
                }
                div { class: "shape-gap" }
                svg { view_box: "{-space} {-space} {2.0 * space} {2.0 * space}",
                    circle { class: "shape-ideal", r: "{space}" }
                    // A new key replaces the labels when the ring's size changes, so they fade in
                    // at their new places.
                    for size in [size] {
                        Labels {
                            key: "{size}",
                            figure: figure.clone(),
                            ring: size * space,
                            is_tight: space < TIGHT_SPACE,
                        }
                    }
                }
                div { class: "shape-body" }
                if figure.balance.is_some() {
                    for index in 0..CONTOURS {
                        div {
                            key: "{index}",
                            class: "shape-contour",
                            style: "--index: {index}; --count: {CONTOURS}",
                        }
                    }
                }
                if let Some(balance) = figure.balance {
                    div { class: "shape-balance",
                        p { "Balance" }
                        p { class: "shape-balance-level", "{format::percent(balance.level)}" }
                        if figure.narrowest() * space > NARROWEST_FOR_STATUS {
                            p { class: "shape-balance-status",
                                StatusSymbol { status: balance.status }
                                "{describe_balance(balance.status)}"
                            }
                        }
                    }
                } else {
                    p { class: "shape-dormant", "Nothing online yet" }
                }
            }
            // A shortcut to what a compact screen isn't showing. The list beside it does the same
            // for the keyboard and for screen readers.
            div { class: "shape-quarters", "aria-hidden": true,
                for &(service, _) in figure.services.iter() {
                    div {
                        key: "{service.name()}",
                        class: "shape-quarter",
                        style: quarter(service),
                        onclick: move |_| shown.show(Panel::Service(service)),
                    }
                }
            }
        }
    }
}

/// The names of the services on the ring, each beside the part of the shape it owns.
#[component]
fn Labels(figure: Figure, ring: f64, is_tight: bool) -> Element {
    // Text stands on the outside of the upper arc and hangs from the lower one, so both read
    // from left to right.
    let upper = ring + 9.0;
    let lower = ring + 19.0;
    // Above or below that is a second line, for a service that is badly short.
    let outer = |radius: f64| radius + 17.0;

    rsx! {
        g { class: "shape-labels",
            path {
                id: "shape-upper-arc",
                d: "M{-upper} 0A{upper} {upper} 0 0 1 {upper} 0",
            }
            path {
                id: "shape-lower-arc",
                d: "M{-lower} 0A{lower} {lower} 0 0 0 {lower} 0",
            }
            path {
                id: "shape-upper-outer-arc",
                d: "M{-outer(upper)} 0A{outer(upper)} {outer(upper)} 0 0 1 {outer(upper)} 0",
            }
            path {
                id: "shape-lower-outer-arc",
                d: "M{-outer(lower)} 0A{outer(lower)} {outer(lower)} 0 0 0 {outer(lower)} 0",
            }
            for (service, running) in figure.services.iter() {
                text {
                    key: "{service.name()}",
                    class: match running {
                        None => "offline",
                        Some(running) if running.status == Status::BadlyShort => "badly-short",
                        Some(_) => "",
                    },
                    textPath {
                        href: if direction(*service) < 0.0 { "#shape-upper-arc" } else { "#shape-lower-arc" },
                        start_offset: "{(180.0 - direction(*service).abs()) / 1.8}%",
                        if is_tight {
                            "{short_label(*service, running.as_ref(), ring)}"
                        } else {
                            "{label(*service, running.as_ref())}"
                        }
                    }
                    if !is_tight && running.is_some_and(|running| running.status == Status::BadlyShort) {
                        textPath {
                            href: if direction(*service) < 0.0 { "#shape-upper-outer-arc" } else { "#shape-lower-outer-arc" },
                            start_offset: "{(180.0 - direction(*service).abs()) / 1.8}%",
                            "{BADLY_SHORT_SYMBOL} {status_word(Status::BadlyShort)}"
                        }
                    }
                }
            }
        }
    }
}

/// The parts of the view that the shape shows.
#[derive(Clone, PartialEq)]
struct Figure {
    /// Every service offered so far, with how it is running if it is online.
    services: Vec<(Service, Option<Running>)>,
    balance: Option<BalanceView>,
}

#[derive(Clone, Copy, PartialEq)]
struct Running {
    efficiency: f64,
    status: Status,
    /// Its worst-met need in words, or `None` when every need is met.
    need: Option<&'static str>,
}

impl Figure {
    fn of(view: &View) -> Self {
        let services = view.services.iter().map(|view| {
            let running = match &view.condition {
                ServiceCondition::Offered | ServiceCondition::ShutDown => None,
                // It needs nothing, so nothing is missing.
                ServiceCondition::Waiting => Some(Running {
                    efficiency: 1.0,
                    status: Status::Healthy,
                    need: None,
                }),
                ServiceCondition::Online(operation) => Some(Running {
                    efficiency: operation.efficiency,
                    status: operation.status,
                    need: operation.cause.map(|cause| describe(Some(cause))),
                }),
            };
            (view.service, running)
        });
        Self {
            services: services.collect(),
            balance: view.balance,
        }
    }

    fn online(&self) -> impl Iterator<Item = (Service, Running)> + '_ {
        self.services
            .iter()
            .filter_map(|&(service, running)| Some((service, running?)))
    }

    /// The ring's radius, as a fraction of the space for it.
    fn ring_size(&self) -> f64 {
        RING_SIZES[self.online().count().min(RING_SIZES.len() - 1)]
    }

    /// The shape's radius in a direction, as a fraction of the space for the ring.
    fn radius_toward(&self, degrees: f64) -> f64 {
        if self.balance.is_none() {
            return self.ring_size() * DOT;
        }
        let missing: f64 = self
            .online()
            .map(|(service, running)| {
                let turn = (degrees - direction(service)).rem_euclid(360.0);
                let apart = turn.min(360.0 - turn);
                if apart < DENT_REACH {
                    let nearness = (1.0 + (PI * apart / DENT_REACH).cos()) / 2.0;
                    nearness * (1.0 - running.efficiency)
                } else {
                    0.0
                }
            })
            .sum();
        self.ring_size() * (1.0 - (1.0 - DEEPEST_DENT) * missing)
    }

    /// The shape's radius where it is most dented, as a fraction of the space for the ring.
    fn narrowest(&self) -> f64 {
        self.online()
            .map(|(service, _)| self.radius_toward(direction(service)))
            .fold(self.ring_size(), f64::min)
    }

    /// The outlines that the stylesheet clips to, as custom properties.
    fn outlines(&self) -> String {
        let body = self.outline(0.0);
        let gap = self.outline(RAY_GAP);
        let inner = self.outline(-CONTOUR_WIDTH);
        format!(
            "--body: polygon({body}); --gap: polygon({gap}); \
             --contour: polygon(evenodd, {body}, {inner})"
        )
    }

    /// The closed outline, moved outward by a number of pixels, as points for `polygon()`.
    fn outline(&self, outward: f64) -> String {
        let points: Vec<String> = (0..=OUTLINE_POINTS)
            .map(|point| {
                let degrees = f64::from(point) * 360.0 / f64::from(OUTLINE_POINTS);
                let (y, x) = degrees.to_radians().sin_cos();
                let radius = self.radius_toward(degrees);
                let along = |axis: f64| {
                    format!(
                        "calc({:.2}% + {:.2}px)",
                        50.0 + 50.0 * radius * axis,
                        outward * axis
                    )
                };
                format!("{} {}", along(x), along(y))
            })
            .collect();
        points.join(", ")
    }

    fn description(&self) -> String {
        let Some(balance) = self.balance else {
            return "The station's shape: a small dot, because nothing is online yet.".into();
        };
        let dents: Vec<String> = self
            .online()
            .filter(|(_, running)| running.need.is_some())
            .map(|(service, running)| {
                format!(
                    "{}, at {}",
                    label(service, Some(&running)),
                    format::percent(running.efficiency)
                )
            })
            .collect();
        let shape = if dents.is_empty() {
            "a full circle, because every online service has all it needs".into()
        } else {
            format!(
                "a circle with a dent for each shortage. {}",
                dents.join("; ")
            )
        };
        format!(
            "Balance {}, {}. The station's shape: {shape}.",
            format::percent(balance.level),
            describe_balance(balance.status).to_lowercase(),
        )
    }
}

fn label(service: Service, running: Option<&Running>) -> String {
    let name = service.name();
    match running {
        None => format!("{name}, offline"),
        Some(Running { need: None, .. }) => name.into(),
        Some(Running {
            need: Some(need), ..
        }) => format!("{name}: {need}"),
    }
}

/// The label as far as it fits in a quarter of a small ring. A service that is badly short has its
/// symbol in front, because there is no room for a second line.
fn short_label(service: Service, running: Option<&Running>, ring: f64) -> String {
    let symbol = match running {
        Some(running) if running.status == Status::BadlyShort => {
            format!("{BADLY_SHORT_SYMBOL} ")
        }
        _ => String::new(),
    };
    let whole = format!("{symbol}{}", label(service, running));
    if whole.chars().count() as f64 * LABEL_CHARACTER < ring * PI / 2.0 {
        whole
    } else {
        format!("{symbol}{}", service.name())
    }
}

fn describe_balance(status: Status) -> &'static str {
    match status {
        Status::Healthy => "Balanced",
        Status::Strained | Status::BadlyShort => status_word(status),
    }
}

/// Where the rays around a service's direction end, on a circle with a radius of 1.
fn ray_ends(service: Service) -> impl Iterator<Item = (f64, f64)> {
    (-4..=4).map(move |step| {
        let degrees = direction(service) + f64::from(step) * 5.0;
        let (y, x) = degrees.to_radians().sin_cos();
        (x, y)
    })
}
