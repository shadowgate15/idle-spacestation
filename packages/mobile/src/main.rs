mod clock;

use clock::MobileClock;
use dioxus::prelude::*;
use ui::{use_clock_provider, GameScreen};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(MobileClock::start);

    rsx! {
        GameScreen {}
    }
}
