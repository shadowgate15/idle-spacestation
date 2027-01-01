use std::{any::Any, rc::Rc, time::Duration};

use gloo_timers::callback::Interval;
use session::{Storage, StorageError, StorageKey};
use wasm_bindgen::{prelude::Closure, JsCast, JsValue};
use web_sys::{EventTarget, VisibilityState};

/// Keeps text in the browser's local storage.
pub struct WebStorage;

impl Storage for WebStorage {
    fn load(&self, key: StorageKey) -> Result<Option<String>, StorageError> {
        local_storage()?.get_item(name(key)).map_err(describe)
    }

    fn save(&self, key: StorageKey, text: &str) -> Result<(), StorageError> {
        local_storage()?.set_item(name(key), text).map_err(describe)
    }

    fn set_station_aside(&self, found_at: Duration) -> Result<(), StorageError> {
        let station = name(StorageKey::Station);
        let text = self.load(StorageKey::Station)?;
        let text = text.ok_or("there is no station to set aside")?;
        let aside = format!("{station}.damaged.{}", found_at.as_millis());
        local_storage()?.set_item(&aside, &text).map_err(describe)
    }

    /// Nothing needs to wait: a save starts and ends without giving other pages a turn.
    fn lock(&self) -> Box<dyn Any> {
        Box::new(())
    }

    /// A page isn't reliably told that it is closing, so being hidden counts as well.
    fn keep_saving(&self, every: Duration, save: Box<dyn Fn() + Send>) {
        let save: Rc<dyn Fn() + Send> = Rc::from(save);
        let window = web_sys::window().expect("the game runs in a window");
        let document = window.document().expect("a window has a document");

        let save_if_leaving = Closure::<dyn Fn(web_sys::Event)>::new({
            let document = document.clone();
            let save = save.clone();
            move |event: web_sys::Event| {
                if event.type_() == "pagehide"
                    || document.visibility_state() == VisibilityState::Hidden
                {
                    save();
                }
            }
        });
        let targets: [(&EventTarget, &str); 2] =
            [(&document, "visibilitychange"), (&window, "pagehide")];
        for (target, event) in targets {
            target
                .add_event_listener_with_callback(event, save_if_leaving.as_ref().unchecked_ref())
                .expect("listening for an event can't fail");
        }
        // The listeners and the timer last as long as the page.
        save_if_leaving.forget();
        Interval::new(every.as_millis() as u32, move || save()).forget();
    }
}

fn name(key: StorageKey) -> &'static str {
    match key {
        StorageKey::Station => "idle-spacestation.station",
        StorageKey::Appearance => "idle-spacestation.appearance",
        StorageKey::Sound => "idle-spacestation.sound",
    }
}

fn local_storage() -> Result<web_sys::Storage, StorageError> {
    web_sys::window()
        .ok_or("there is no window")?
        .local_storage()
        .map_err(describe)?
        .ok_or_else(|| "this browser has no local storage".into())
}

fn describe(error: JsValue) -> StorageError {
    format!("{error:?}").into()
}
