use dioxus::prelude::*;
use game::{Action, Refusal, Station, View};

/// The station being played, shared with every region of the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct GameState {
    station: Signal<Station>,
    view: Memo<View>,
}

impl GameState {
    /// What the player can know now. Reading it subscribes the component to changes.
    pub fn view(&self) -> ReadableRef<'_, Memo<View>> {
        self.view.read()
    }

    pub fn apply(mut self, action: Action) -> Result<(), Refusal> {
        self.station.write().apply(action)
    }

    /// Whether an action is allowed now. Reading it subscribes the component to changes.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.station.read().check(action)
    }
}

/// Starts a new station and shares it with the components below.
pub fn use_game_provider() -> GameState {
    let station = use_signal(|| Station::new("Long Patience"));
    let view = use_memo(move || station.read().view());
    use_context_provider(|| GameState { station, view })
}

pub fn use_game() -> GameState {
    use_context()
}
