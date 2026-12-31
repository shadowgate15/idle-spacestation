mod app_data;
mod clock;
mod orientation;
mod whole_screen;

use app_data::app_data;
use clock::MobileClock;
use dioxus::mobile::tao::event::Event;
use dioxus::mobile::use_wry_event_handler;
use dioxus::prelude::*;
use file_storage::FileStorage;
use orientation::{sideways_window, stay_sideways};
use ui::{use_clock_provider, use_out_of_sight_provider, use_storage_provider, GameScreen};
use whole_screen::cover_whole_screen;

fn main() {
    LaunchBuilder::mobile()
        .with_cfg(sideways_window())
        .launch(App);
}

#[component]
fn App() -> Element {
    use_hook(stay_sideways);
    use_hook(cover_whole_screen);
    use_clock_provider(MobileClock::start);
    use_storage_provider(FileStorage::new(app_data()));

    // The system may stop the app at any time once the player has left it, without saying so.
    let mut is_out_of_sight = use_out_of_sight_provider();
    use_wry_event_handler(move |event, _| match event {
        Event::Suspended => {
            file_storage::save_now();
            is_out_of_sight.set(true);
        }
        Event::Resumed => is_out_of_sight.set(false),
        _ => {}
    });

    rsx! {
        GameScreen {}
    }
}
