mod clock;

use clock::DesktopClock;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use ui::{use_clock_provider, GameScreen};

fn main() {
    let window = WindowBuilder::new()
        .with_title("Idle Spacestation")
        .with_inner_size(LogicalSize::new(1280.0, 800.0));

    LaunchBuilder::desktop()
        .with_cfg(Config::new().with_window(window))
        .launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(DesktopClock::start);

    rsx! {
        GameScreen {}
    }
}
