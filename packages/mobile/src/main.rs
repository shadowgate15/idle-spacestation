mod clock;
mod storage;

use clock::MobileClock;
use dioxus::prelude::*;
use storage::MobileStorage;
use ui::{use_clock_provider, use_storage_provider, GameScreen};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(MobileClock::start);
    use_storage_provider(MobileStorage);

    rsx! {
        GameScreen {}
    }
}
