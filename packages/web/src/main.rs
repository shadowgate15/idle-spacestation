mod clock;
mod storage;

use clock::WebClock;
use dioxus::prelude::*;
use storage::WebStorage;
use ui::{use_clock_provider, use_storage_provider, GameScreen};

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(WebClock::start);
    use_storage_provider(WebStorage);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Title { "Idle Spacestation" }
        GameScreen {}
    }
}
