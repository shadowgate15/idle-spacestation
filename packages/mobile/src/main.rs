mod app_data;
mod orientation;
#[cfg(target_os = "ios")]
mod page;
#[cfg(target_os = "ios")]
mod scene;
mod whole_screen;
#[cfg(target_os = "ios")]
mod window_controls;

use app_data::app_data;
use dioxus::mobile::tao::event::Event;
use dioxus::mobile::use_wry_event_handler;
use dioxus::prelude::*;
use file_storage::FileStorage;
use orientation::{sideways_window, stay_sideways};
#[cfg(target_os = "ios")]
use ui::use_kept_session_provider;
use ui::{use_out_of_sight_provider, use_storage_provider, use_wait_provider, GameScreen};
use whole_screen::cover_whole_screen;

fn main() {
    #[cfg(target_os = "ios")]
    scene::register_scene_delegate();

    LaunchBuilder::mobile()
        .with_cfg(sideways_window())
        .launch(App);
}

#[component]
fn App() -> Element {
    // First, because joining the scene sets the window's size, which the others work from.
    #[cfg(target_os = "ios")]
    use_hook(scene::join_scene);
    #[cfg(target_os = "ios")]
    use_kept_session_provider(use_hook(page::watch_page));
    use_hook(stay_sideways);
    use_hook(cover_whole_screen);
    #[cfg(target_os = "ios")]
    use_hook(window_controls::keep_clear_of_window_controls);

    use_wait_provider(tokio::time::sleep);
    use_storage_provider(FileStorage::new(app_data()));

    // The system may stop the app at any time once the player has left it, without saying so.
    let mut is_out_of_sight = use_out_of_sight_provider();
    use_wry_event_handler(move |event, _| match event {
        Event::Suspended => {
            file_storage::save_now();
            is_out_of_sight.set(true);
        }
        Event::Resumed => {
            is_out_of_sight.set(false);
            #[cfg(target_os = "ios")]
            page::reopen_ended_page();
        }
        _ => {}
    });

    rsx! {
        GameScreen {}
    }
}
