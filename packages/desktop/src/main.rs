mod clock;
mod storage;

use clock::DesktopClock;
use dioxus::desktop::tao::event::Event;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use storage::DesktopStorage;
use ui::{use_clock_provider, use_storage_provider, GameScreen};

fn main() {
    let window = WindowBuilder::new()
        .with_title("Idle Spacestation")
        .with_inner_size(LogicalSize::new(1280.0, 800.0));

    // This is the only event that comes with every way of closing the app: quitting from the menu
    // doesn't close the window first, and closing the window from code doesn't request it.
    let config = Config::new()
        .with_window(window)
        .with_custom_event_handler(|event, _| {
            if let Event::LoopDestroyed = event {
                storage::save_on_exit();
            }
        });

    LaunchBuilder::desktop().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(DesktopClock::start);
    use_storage_provider(DesktopStorage);

    rsx! {
        GameScreen {}
    }
}
