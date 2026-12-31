//! The station's sound: a hum that follows its balance, and a short cue when something happens.
//! This decides what should be heard, and `engine.js` makes it in the browser or webview.

mod cue;
mod hum;
mod settings;

use dioxus::document::{self, Eval};
use dioxus::logger::tracing;
use dioxus::prelude::*;
use serde::Serialize;

use crate::clock::calendar_time;
use crate::game_state::GameState;
use cue::{Cue, CuePicker};
use hum::Hum;
use settings::use_sound_settings_provider;
pub use settings::{use_sound_settings, SoundSettings, CAN_PLAY_IN_BACKGROUND};

/// What `engine.js` can be told.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Message {
    Hum(Hum),
    Cue(Cue),
    Settings(SoundSettings),
    IsOutOfSight(bool),
}

/// Whether the platform says that the player can't see the game.
#[derive(Clone, Copy)]
struct IsOutOfSight(Signal<bool>);

/// Lets a platform say when the game is out of sight, because its window is minimized or the player
/// has left the app. Only some webviews tell the page themselves.
/// Call it in a component above `GameScreen`.
pub fn use_out_of_sight_provider() -> Signal<bool> {
    use_context_provider(|| IsOutOfSight(Signal::new(false))).0
}

/// Gives the station its sound for as long as the component is there.
pub fn use_sound_provider(game: GameState) {
    let settings = use_sound_settings_provider();
    let is_out_of_sight = use_hook(try_consume_context::<IsOutOfSight>);
    let hum = use_memo(move || Hum::of(&game.view()));

    // Effects wait for the page, which has to be there to run the engine.
    let mut engine = use_signal(|| None::<Eval>);
    use_effect(move || engine.set(Some(document::eval(include_str!("engine.js")))));
    let tell = move |message: Message| {
        let Some(engine) = engine() else { return };
        if let Err(error) = engine.send(message) {
            tracing::error!("Couldn't reach the sound engine: {error}");
        }
    };

    use_effect(move || tell(Message::Settings(settings())));
    use_effect(move || tell(Message::Hum(hum())));
    use_effect(move || {
        if let Some(IsOutOfSight(is_out_of_sight)) = is_out_of_sight {
            tell(Message::IsOutOfSight(is_out_of_sight()));
        }
    });

    let mut picker = use_hook(|| CopyValue::new(CuePicker::default()));
    use_effect(move || {
        let cue = picker.write().pick(game.take_events(), calendar_time());
        if let Some(cue) = cue {
            tell(Message::Cue(cue));
        }
    });
}
