//! Taking part in iOS's scenes, which Dioxus 0.7 leaves out. An app built with the iOS 27 SDK has to,
//! or the system stops it as it opens.
//!
//! The system gives an app its place on the screen as a scene, and tells the scene, no longer the
//! app, when the player leaves or returns. This puts the app's window in its scene and passes that
//! news on to where Dioxus still listens for it.
//!
//! `ios/Info.plist` names [`SceneDelegate`] to the system. Once Dioxus handles scenes itself
//! (<https://github.com/DioxusLabs/dioxus/issues/5853>), remove this file and that entry.

// Dioxus only hears of the player leaving through deprecated calls. A scene's `coordinateSpace` is
// deprecated too, but still works.
#![allow(deprecated)]

use std::cell::RefCell;

use dioxus::mobile::tao::platform::ios::WindowExtIOS;
use dioxus::mobile::wry::WebViewExtIOS;
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{define_class, ClassType, MainThreadMarker, MainThreadOnly, Message};
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UICoordinateSpace, UIResponder, UIScene,
    UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIView, UIViewAutoresizing,
    UIWindow, UIWindowScene, UIWindowSceneDelegate,
};

thread_local! {
    static WINDOW: RefCell<Option<AppWindow>> = const { RefCell::new(None) };
    static SCENE: RefCell<Option<Retained<UIWindowScene>>> = const { RefCell::new(None) };
}

#[derive(Clone)]
struct AppWindow {
    window: Retained<UIWindow>,
    web_view: Retained<UIView>,
}

/// Lets the system find [`SceneDelegate`] by name. Call it before the app launches.
pub fn register_scene_delegate() {
    let _ = SceneDelegate::class();
}

/// Shows the app's window in its scene, now or once there is one. Call it once the window exists.
pub fn join_scene() {
    let context = dioxus::mobile::window();
    // SAFETY: tao's window is a `UIWindow`, and it lives as long as the app does.
    let window = unsafe { Retained::retain(context.window.ui_window().cast::<UIWindow>()) }
        .expect("the app's window exists while its components run");
    let web_view = context.webview.webview();
    let web_view: &UIView = &web_view;

    WINDOW.set(Some(AppWindow {
        window,
        web_view: web_view.retain(),
    }));
    show_window_in_scene();
}

fn show_window_in_scene() {
    let (Some(AppWindow { window, web_view }), Some(scene)) = (
        WINDOW.with_borrow(Clone::clone),
        SCENE.with_borrow(Clone::clone),
    ) else {
        return;
    };

    // Dioxus made and showed the window before there was a scene to say which way up the phone is,
    // how big the screen is, or where the notch is. Hide it and take its contents out, so that iOS
    // works all of that out afresh.
    let contents = window.rootViewController();
    window.setHidden(true);
    window.setRootViewController(None);
    window.setWindowScene(Some(&scene));
    window.setFrame(scene.coordinateSpace().bounds());
    window.setRootViewController(contents.as_deref());
    window.makeKeyAndVisible();
    window.layoutIfNeeded();
    // The web view would stretch its margins too, which goes wrong if it was made with no size, and
    // can round to a gap at the edge as an iPad's window is resized.
    if let Some(parent) = web_view.superview() {
        web_view.setFrame(parent.bounds());
        web_view.setAutoresizingMask(
            UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
        );
    }
}

fn tell_dioxus(
    mtm: MainThreadMarker,
    tell: impl FnOnce(&ProtocolObject<dyn UIApplicationDelegate>, &UIApplication),
) {
    let app = UIApplication::sharedApplication(mtm);
    // SAFETY: the system keeps the app's delegate, which tao gave it, for as long as the app runs.
    if let Some(delegate) = unsafe { app.delegate() } {
        tell(&delegate, &app);
    }
}

define_class!(
    // SAFETY: `UIResponder` has no subclassing requirements, and this doesn't implement `Drop`.
    #[unsafe(super(UIResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "SpacestationSceneDelegate"]
    struct SceneDelegate;

    unsafe impl NSObjectProtocol for SceneDelegate {}

    unsafe impl UISceneDelegate for SceneDelegate {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(
            &self,
            scene: &UIScene,
            _session: &UISceneSession,
            _options: &UISceneConnectionOptions,
        ) {
            SCENE.set(scene.downcast_ref::<UIWindowScene>().map(Message::retain));
            show_window_in_scene();
        }

        /// The system may drop the scene of an app in the background, and connect a new one when the
        /// player returns.
        #[unsafe(method(sceneDidDisconnect:))]
        fn did_disconnect(&self, _scene: &UIScene) {
            SCENE.set(None);
        }

        #[unsafe(method(sceneDidBecomeActive:))]
        fn did_become_active(&self, _scene: &UIScene) {
            tell_dioxus(self.mtm(), |dioxus, app| {
                dioxus.applicationDidBecomeActive(app)
            });
        }

        #[unsafe(method(sceneWillResignActive:))]
        fn will_resign_active(&self, _scene: &UIScene) {
            tell_dioxus(self.mtm(), |dioxus, app| {
                dioxus.applicationWillResignActive(app)
            });
        }
    }

    unsafe impl UIWindowSceneDelegate for SceneDelegate {}
);
