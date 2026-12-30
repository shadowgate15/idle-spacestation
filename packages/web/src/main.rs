use dioxus::prelude::*;
use ui::GameScreen;

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Title { "Idle Spacestation" }
        GameScreen {}
    }
}
