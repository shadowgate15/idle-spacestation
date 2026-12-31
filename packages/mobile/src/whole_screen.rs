//! Letting the page reach every edge of the screen on iOS.

/// Call it once the app's window exists and before its page loads. It does nothing elsewhere.
///
/// `viewport-fit=cover` alone isn't enough. By the time the web view reads that, it has worked out
/// how wide the page is with the notch's strips left out, and it only does so again when its size
/// changes.
pub fn cover_whole_screen() {
    #[cfg(target_os = "ios")]
    {
        use dioxus::mobile::wry::WebViewExtIOS;
        use objc2::{msg_send, rc::Retained, runtime::NSObject};
        use objc2_core_foundation::CGRect;

        /// `UIScrollViewContentInsetAdjustmentNever`.
        const NEVER: isize = 2;

        let web_view = dioxus::mobile::window().webview.webview();
        // SAFETY: these are public UIKit and WebKit properties of these types, and the app's
        // components run on the main thread.
        unsafe {
            let scroll_view: Retained<NSObject> = msg_send![&*web_view, scrollView];
            let _: () = msg_send![&*scroll_view, setContentInsetAdjustmentBehavior: NEVER];

            let frame: CGRect = msg_send![&*web_view, frame];
            let mut shorter = frame;
            shorter.size.height -= 1.0;
            let _: () = msg_send![&*web_view, setFrame: shorter];
            let _: () = msg_send![&*web_view, setFrame: frame];
        }
    }
}
