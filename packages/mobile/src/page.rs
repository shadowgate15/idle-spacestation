//! Opening the game's page again once iOS has ended it.
//!
//! The page runs in a process of its own. iOS ends that to free memory, mostly while the player is
//! in another app, and leaves the game running behind a blank screen. Dioxus 0.7 doesn't notice, and
//! it refuses to load a page twice in one window. So this opens another window, which carries on with
//! the same session, and closes the one that lost its page.
//!
//! Once Dioxus handles this itself (<https://github.com/DioxusLabs/dioxus/issues/5885>), remove this
//! file.

use std::cell::{Cell, RefCell};

use dioxus::mobile::wry::WebViewExtIOS;
use dioxus::mobile::DesktopContext;
use dioxus::prelude::*;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Imp, NSObject, Sel};
use objc2::{msg_send, sel, MainThreadMarker};
use objc2_ui_kit::{UIApplication, UIApplicationState};
use ui::KeptSession;

use crate::orientation::sideways_window;
use crate::App;

thread_local! {
    static OPEN: RefCell<Option<OpenPage>> = const { RefCell::new(None) };
    static HAS_ENDED: Cell<bool> = const { Cell::new(false) };
}

/// What it takes to open another page in place of the one the player has.
struct OpenPage {
    window: DesktopContext,
    session: KeptSession,
}

/// The session for this page to show, which is the last page's if there was one. Call it once the
/// page's window exists.
pub fn watch_page() -> KeptSession {
    let window = dioxus::mobile::window();
    let session = try_consume_context::<KeptSession>().unwrap_or_default();

    let web_view = window.webview.webview();
    // SAFETY: this is a public property of a web view, and the app's components run on the main
    // thread. Wry gives every web view a delegate.
    let delegate: Retained<NSObject> = unsafe { msg_send![&*web_view, navigationDelegate] };
    let method = delegate
        .class()
        .instance_method(sel!(webViewWebContentProcessDidTerminate:))
        .expect("wry's delegate is told when a page ends");
    let told: extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) = page_ended;
    // SAFETY: `page_ended` has the signature that WebKit declares for this method. Wry's own does
    // nothing unless it is given a handler, which Dioxus doesn't do.
    unsafe {
        method.set_implementation(std::mem::transmute::<
            extern "C-unwind" fn(&AnyObject, Sel, &AnyObject),
            Imp,
        >(told));
    }

    OPEN.set(Some(OpenPage {
        window,
        session: session.clone(),
    }));
    session
}

extern "C-unwind" fn page_ended(_delegate: &AnyObject, _: Sel, _web_view: &AnyObject) {
    HAS_ENDED.set(true);
    // In the background, a new page would only take up memory that the system wants back.
    let app = UIApplication::sharedApplication(MainThreadMarker::new().expect("WebKit's thread"));
    if app.applicationState() == UIApplicationState::Active {
        reopen_ended_page();
    }
}

/// Opens the page again if it has ended. Call it when the player returns.
pub fn reopen_ended_page() {
    if !HAS_ENDED.take() {
        return;
    }
    let Some(OpenPage { window, session }) = OPEN.take() else {
        return;
    };
    let app = VirtualDom::new(App).with_root_context(session);
    // The new window comes first, because the app exits once it has none.
    window.new_window(app, sideways_window());
    window.close();
}
