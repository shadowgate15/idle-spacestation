mod clock;

use clock::WebClock;
use dioxus::prelude::*;
use ui::{use_clock_provider, GameScreen};

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(WebClock::start);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Title { "Idle Spacestation" }
        GameScreen {}
    }
}
