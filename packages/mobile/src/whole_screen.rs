//! Letting the page reach every edge of the screen on iOS, and nothing of the system's cover it.

/// Call it once the app's window exists and before its page loads. It does nothing elsewhere.
///
/// `viewport-fit=cover` alone isn't enough. By the time the web view reads that, it has worked out
/// how wide the page is with the notch's strips left out, and it only does so again when its size
/// changes.
pub fn cover_whole_screen() {
    #[cfg(target_os = "ios")]
    {
        use dioxus::mobile::wry::WebViewExtIOS;
        use objc2::{available, msg_send, rc::Retained, runtime::NSObject};
        use objc2_core_foundation::CGRect;
        use objc2_ui_kit::{UIView, UIViewAutoresizing};

        /// `UIScrollViewContentInsetAdjustmentNever`.
        const NEVER: isize = 2;

        let web_view = dioxus::mobile::window().webview.webview();
        let web_view: &UIView = &web_view;
        // SAFETY: these are public UIKit and WebKit properties of these types, and the app's
        // components run on the main thread.
        unsafe {
            let scroll_view: Retained<NSObject> = msg_send![web_view, scrollView];
            let _: () = msg_send![&*scroll_view, setContentInsetAdjustmentBehavior: NEVER];

            // iOS 26 blurs what scrolls under the top of the screen, but nothing in the game does.
            if available!(ios = 26.0) {
                let blur: Retained<NSObject> = msg_send![&*scroll_view, topEdgeEffect];
                let _: () = msg_send![&*blur, setHidden: true];
            }

            // Otherwise its margins stretch with it, and can round to a gap at the edge as an iPad's
            // window is resized.
            web_view.setAutoresizingMask(
                UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
            );

            let frame: CGRect = msg_send![web_view, frame];
            let mut shorter = frame;
            shorter.size.height -= 1.0;
            let _: () = msg_send![web_view, setFrame: shorter];
            let _: () = msg_send![web_view, setFrame: frame];
        }
    }
}
