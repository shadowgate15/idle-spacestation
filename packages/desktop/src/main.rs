mod clock;

use clock::DesktopClock;
use dioxus::desktop::tao::event::{Event, WindowEvent};
use dioxus::desktop::{use_wry_event_handler, window, Config, LogicalSize, WindowBuilder};
use dioxus::prelude::*;
use file_storage::FileStorage;
use ui::{use_clock_provider, use_out_of_sight_provider, use_storage_provider, GameScreen};

fn main() {
    let window = WindowBuilder::new()
        .with_title("Idle Spacestation")
        .with_inner_size(LogicalSize::new(1280.0, 800.0));

    // Linux takes a window's icon from here. The other systems take it from the app itself.
    #[cfg(target_os = "linux")]
    let window = window.with_window_icon(
        dioxus::desktop::icon_from_memory(include_bytes!("../../app-icon/exports/linux/256.png"))
            .ok(),
    );

    // This is the only event that comes with every way of closing the app: quitting from the menu
    // doesn't close the window first, and closing the window from code doesn't request it.
    let config = Config::new()
        .with_window(window)
        .with_custom_event_handler(|event, _| {
            if let Event::LoopDestroyed = event {
                file_storage::save_on_exit();
            }
        });

    LaunchBuilder::desktop().with_cfg(config).launch(App);
}

#[component]
fn App() -> Element {
    use_clock_provider(DesktopClock::start);
    use_storage_provider(FileStorage::new(dirs::data_dir()));

    // There is no event for being minimized, but it always comes with one of these. On macOS it
    // doesn't, but there the page is told that it is hidden.
    let mut is_out_of_sight = use_out_of_sight_provider();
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
            if *is_out_of_sight.peek() != is_minimized_now {
                is_out_of_sight.set(is_minimized_now);
            }
        }
    });

    rsx! {
        GameScreen {}
    }
}
