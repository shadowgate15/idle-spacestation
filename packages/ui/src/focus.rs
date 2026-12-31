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
