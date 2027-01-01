//! Keeping the game clear of an iPad window's own controls.
//!
//! From iPadOS 26 an app can be a window, with buttons over its top left corner to close, shrink and
//! enlarge it. The system doesn't count them as taking room from the page, so this does, by adding
//! their height to the room that `--edge-top` in the page's `theme.css` is given.

use dioxus::mobile::tao::platform::ios::WindowExtIOS;
use objc2::rc::Retained;
use objc2::{available, define_class, msg_send, MainThreadOnly};
use objc2_ui_kit::{
    UIDevice, UIEdgeInsets, UIUserInterfaceIdiom, UIView, UIViewLayoutRegion,
    UIViewLayoutRegionAdaptivityAxis, UIWindow,
};

/// The app's only window, which exists while its components run.
pub fn app_window() -> Retained<UIWindow> {
    let window = dioxus::mobile::window().window.ui_window();
    // SAFETY: tao's window is a `UIWindow`, and it lives as long as the app does.
    unsafe { Retained::retain(window.cast::<UIWindow>()) }
        .expect("the app's window exists while its components run")
}

/// Call it once the app's window exists. It does nothing on a phone or before iPadOS 26.
pub fn keep_clear_of_window_controls() {
    let window = app_window();
    // A phone's round corners would count too, and there the game allows for them already.
    let is_tablet =
        UIDevice::currentDevice(window.mtm()).userInterfaceIdiom() == UIUserInterfaceIdiom::Pad;
    if !available!(ios = 26.0) || !is_tablet {
        return;
    }

    let clear = UIViewLayoutRegion::safeAreaLayoutRegionWithCornerAdaptation(
        UIViewLayoutRegionAdaptivityAxis::Vertical,
    );
    let clear = window.layoutGuideForLayoutRegion(&clear);
    // SAFETY: `init` is `UIView`'s own, and the class adds no state to set up.
    let ruler: Retained<ClearArea> = unsafe { msg_send![ClearArea::alloc(window.mtm()), init] };
    ruler.setHidden(true);
    ruler.setTranslatesAutoresizingMaskIntoConstraints(false);
    window.addSubview(&ruler);
    for constraint in [
        ruler
            .topAnchor()
            .constraintEqualToAnchor(&clear.topAnchor()),
        ruler
            .bottomAnchor()
            .constraintEqualToAnchor(&window.bottomAnchor()),
        ruler
            .leadingAnchor()
            .constraintEqualToAnchor(&window.leadingAnchor()),
        ruler
            .trailingAnchor()
            .constraintEqualToAnchor(&window.trailingAnchor()),
    ] {
        constraint.setActive(true);
    }
}

define_class!(
    /// An invisible view from the bottom of the window's controls to the bottom of the window. The
    /// system lays it out again whenever either moves, which nothing else reports.
    // SAFETY: `UIView` has no subclassing requirements that this breaks, and this doesn't implement
    // `Drop`.
    #[unsafe(super(UIView))]
    #[thread_kind = MainThreadOnly]
    #[name = "SpacestationClearArea"]
    struct ClearArea;

    impl ClearArea {
        #[unsafe(method(layoutSubviews))]
        fn layout_subviews(&self) {
            // SAFETY: the method is `UIView`'s own.
            let _: () = unsafe { msg_send![super(self), layoutSubviews] };

            self.pass_on_room();
        }

        /// The room for the status bar can change while this stays where it is.
        #[unsafe(method(safeAreaInsetsDidChange))]
        fn safe_area_insets_did_change(&self) {
            // SAFETY: the method is `UIView`'s own.
            let _: () = unsafe { msg_send![super(self), safeAreaInsetsDidChange] };
            self.pass_on_room();
        }
    }
);

impl ClearArea {
    /// Gives the page the room between the system's own and the bottom of the controls.
    fn pass_on_room(&self) {
        let Some(window) = self.window() else { return };
        let Some(contents) = window.rootViewController() else {
            return;
        };
        let top = (self.frame().origin.y - window.safeAreaInsets().top).max(0.0);
        if contents.additionalSafeAreaInsets().top != top {
            contents.setAdditionalSafeAreaInsets(UIEdgeInsets {
                top,
                left: 0.0,
                bottom: 0.0,
                right: 0.0,
            });
        }
    }
}
