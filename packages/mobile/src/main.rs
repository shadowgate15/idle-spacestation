mod app_data;
mod clock;
#[cfg(target_os = "ios")]
mod scene;

use app_data::app_data;
use clock::MobileClock;
use dioxus::mobile::tao::event::Event;
use dioxus::mobile::use_wry_event_handler;
use dioxus::prelude::*;
use file_storage::FileStorage;
use ui::{use_clock_provider, use_out_of_sight_provider, use_storage_provider, GameScreen};

fn main() {
    #[cfg(target_os = "ios")]
    scene::register_scene_delegate();

    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    #[cfg(target_os = "ios")]
    use_hook(scene::join_scene);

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
