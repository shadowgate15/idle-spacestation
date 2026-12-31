//! A box over the middle of the screen that has to be closed before anything behind it can be used.

use dioxus::prelude::*;

use crate::focus::{focus, Mounted};

const DIALOG_CSS: Asset = asset!("/assets/styling/dialog.css");

/// Takes the focus when it opens and keeps it inside. Whoever opens it also makes the rest of the
/// screen `inert`, and puts the focus back afterwards. The station keeps running behind it.
#[component]
pub fn Dialog(
    /// The id of the heading that names it.
    labelled_by: &'static str,
    /// The first and last controls inside, which Tab goes round between.
    first_control: Signal<Mounted>,
    last_control: Signal<Mounted>,
    /// Called when the player presses Escape.
    onclose: EventHandler,
    children: Element,
) -> Element {
    rsx! {
        document::Stylesheet { href: DIALOG_CSS }

        div {
            class: "dialog-backdrop",
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    onclose.call(());
                }
            },
            // Pressing on the backdrop would otherwise take the focus out of the dialog.
            onmousedown: move |event| event.prevent_default(),
            // Tab reaches these only on its way out of the dialog, and is sent round to the other end.
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(last_control()),
            }
            section {
                class: "dialog",
                role: "dialog",
                "aria-modal": true,
                "aria-labelledby": labelled_by,
                tabindex: -1,
                onmounted: move |event| focus(Some(event.data())),
                onmousedown: move |event| event.stop_propagation(),
                {children}
            }
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(first_control()),
            }
        }
    }
}
