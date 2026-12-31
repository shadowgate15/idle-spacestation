mod clock;
mod storage;

use clock::WebClock;
use dioxus::prelude::*;
use storage::WebStorage;
use ui::{use_clock_provider, use_storage_provider, GameScreen};

/// Drawn by `app-icon`. The manifest names the files beside it, so they stay in one folder.
const ICON: Asset = asset!("/assets/icon");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(WebClock::start);
    use_storage_provider(WebStorage);

    rsx! {
        document::Link { rel: "icon", href: "{ICON}/favicon.ico", sizes: "32x32" }
        document::Link {
            rel: "icon",
            href: "{ICON}/favicon.svg",
            r#type: "image/svg+xml",
        }
        document::Link { rel: "apple-touch-icon", href: "{ICON}/apple-touch-icon.png" }
        document::Link { rel: "manifest", href: "{ICON}/manifest.webmanifest" }
        document::Meta { name: "apple-mobile-web-app-title", content: "Spacestation" }
        document::Title { "Idle Spacestation" }
        GameScreen {}
    }
}
