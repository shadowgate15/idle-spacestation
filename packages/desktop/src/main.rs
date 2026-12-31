mod clock;
mod storage;

use clock::DesktopClock;
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_wry_event_handler, window, Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use storage::DesktopStorage;
use ui::{use_clock_provider, use_minimized_provider, use_storage_provider, GameScreen};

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

    // There is no event for being minimized, but it always comes with one of these. On macOS it
    // doesn't, but there the page is told that it is hidden.
    let mut is_minimized = use_minimized_provider();
    use_wry_event_handler(move |event, _| {
        if cfg!(target_os = "macos") {
            return;
        }
        if let Event::WindowEvent {
            event: WindowEvent::Resized(_) | WindowEvent::Focused(_),
            ..
        } = event
        {
            let is_minimized_now = window().is_minimized();
            if *is_minimized.peek() != is_minimized_now {
                is_minimized.set(is_minimized_now);
            }
        }
    });

    rsx! {
        GameScreen {}
    }
}
