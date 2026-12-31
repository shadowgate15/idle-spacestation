use dioxus::prelude::*;
use game::Status;

const STATUS_LINE_CSS: Asset = asset!("/assets/styling/status_line.css");

pub fn status_word(status: Status) -> &'static str {
    match status {
        Status::Healthy => "Healthy",
        Status::Strained => "Strained",
        Status::BadlyShort => "Badly short",
    }
}

/// A status shown by symbol, word and color, followed by the detail given as children.
#[component]
pub fn StatusLine(status: Status, children: Element) -> Element {
    let class = match status {
        Status::Healthy => "healthy",
        Status::Strained => "strained",
        Status::BadlyShort => "badly-short",
    };

    rsx! {
        document::Stylesheet { href: STATUS_LINE_CSS }

        p { class: "status-line {class}",
            StatusSymbol { status }
            span {
                // The symbol says it too.
                span { class: "spare-words", "{status_word(status)}, " }
                {children}
            }
        }
    }
}

/// The symbol of a status, in the color and size of the text around it.
#[component]
pub fn StatusSymbol(status: Status) -> Element {
    rsx! {
        document::Stylesheet { href: STATUS_LINE_CSS }

        svg {
            class: "status-symbol",
            "aria-hidden": true,
            view_box: "0 0 16 16",
            match status {
                Status::Healthy => rsx! {
                    circle {
                        cx: "8",
                        cy: "8",
                        r: "7.5",
                        fill: "currentColor",
                    }
                    path { class: "status-symbol-tick", d: "M4.4 8.3 7 10.8l4.7-5.3" }
                },
                Status::Strained => rsx! {
                    circle { cx: "8", cy: "8", r: "6.6" }
                    path { d: "M8 1.4a6.6 6.6 0 0 1 0 13.2z", fill: "currentColor" }
                },
                Status::BadlyShort => rsx! {
                    path { d: "M8 1 15.6 15H.4z", stroke_linejoin: "round" }
                    path { d: "M8 5.6v4.6M8 11.4v1.8" }
                },
            }
        }
    }
}
