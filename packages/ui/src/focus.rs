//! Moving the keyboard's focus.

use std::rc::Rc;

use dioxus::prelude::*;

/// An element that may not be on screen yet.
pub type Mounted = Option<Rc<MountedData>>;

/// Moves the keyboard to an element. Failing only leaves the focus where it was.
pub fn focus(element: Mounted) {
    if let Some(element) = element {
        spawn(async move {
            _ = element.set_focus(true).await;
        });
    }
}

/// Moves the keyboard to an element and scrolls it to the top of what it is in, so that there is
/// room for what follows it. That matters most once a phone's keyboard covers the rest.
pub fn focus_at_top(element: Rc<MountedData>) {
    spawn(async move {
        _ = element.set_focus(true).await;
        _ = element.scroll_to(ScrollBehavior::Instant).await;
    });
}

/// Moves the keyboard to an element if whatever had the focus has disappeared, but not if the player
/// has moved on to something else.
pub fn focus_if_lost(element: Rc<MountedData>) {
    spawn(async move {
        let is_lost = document::eval(
            "return !document.activeElement || document.activeElement === document.body;",
        );
        if is_lost.join().await.unwrap_or(false) {
            _ = element.set_focus(true).await;
        }
    });
}
