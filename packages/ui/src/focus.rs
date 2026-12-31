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

/// Moves the focus to an element whenever `is_open` turns false, for when a dialog has closed.
pub fn use_focus_after(is_open: ReadSignal<bool>, element: Signal<Mounted>) {
    let mut was_open = use_signal(|| false);
    // An effect runs once the screen is updated. Until then nothing behind the dialog can have the
    // focus.
    use_effect(move || {
        let is_open = is_open();
        if was_open.replace(is_open) && !is_open {
            focus(element.peek().clone());
        }
    });
}
