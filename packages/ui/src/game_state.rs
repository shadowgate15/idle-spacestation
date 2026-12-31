use std::{sync::Arc, time::Duration};

use dioxus::prelude::*;
use game::{Absence, Action, Event, Refusal, View};

use crate::clock::use_clock;
use crate::live_station::LiveStation;
use crate::saving::{new_station, use_saved_station};

/// How often the station catches up with the clock.
const UPDATE_EVERY: Duration = Duration::from_millis(250);

/// The station being played, shared with every region of the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct GameState {
    /// The signal tells components about changes. The station itself is shared with saving, which
    /// must still reach it when signals are stalled or gone.
    station: Signal<Arc<LiveStation>>,
    view: Memo<View>,
    absence: Memo<Option<Absence>>,
    notice: Signal<Option<String>>,
    start_over: Callback,
}

impl GameState {
    /// What the player can know now. Reading it subscribes the component to changes.
    pub fn view(&self) -> ReadableRef<'_, Memo<View>> {
        self.view.read()
    }

    pub fn apply(mut self, action: Action) -> Result<(), Refusal> {
        self.station.write().lock().apply(action)
    }

    pub fn advance(mut self, elapsed: Duration) {
        self.station.write().lock().advance(elapsed);
    }

    /// Whether an action is allowed now. Reading it subscribes the component to changes.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.station.read().lock().check(action)
    }

    /// What the player needs to be told about their save, until they dismiss it.
    pub fn notice(&self) -> Option<String> {
        self.notice.read().clone()
    }

    pub fn dismiss_notice(mut self) {
        self.notice.set(None);
    }

    /// What the station did while the player was away, until they dismiss it.
    pub fn absence(&self) -> Option<Absence> {
        self.absence.read().clone()
    }

    pub fn dismiss_absence(mut self) {
        self.station.write().dismiss_absence();
    }

    /// What has happened since this was last called, which only the sound may do: each event is
    /// reported once. Calling it subscribes the component to changes.
    pub fn take_events(&self) -> Vec<Event> {
        self.station.read().lock().take_events()
    }

    /// Replaces the station and its save with a new one.
    pub fn start_over(self) {
        self.start_over.call(());
    }
}

/// Resumes the saved station or starts a new one, keeps it running and shares it with the components below.
pub fn use_game_provider() -> GameState {
    let saved = use_saved_station();
    let mut station = use_signal(|| saved.station.clone());
    let view = use_memo(move || station.read().lock().view());
    let absence = use_memo(move || station.read().absence());
    let clock = use_clock();
    let start_over = use_callback({
        let saved = saved.clone();
        move |()| {
            // Saving shares this same station, so every later save is of the new one.
            station.write().replace(new_station());
            saved.on_replaced();
        }
    });
    let game = use_context_provider(|| GameState {
        station,
        view,
        absence,
        notice: saved.notice,
        start_over,
    });

    use_future(move || {
        let clock = clock.clone();
        let saved = saved.clone();
        async move {
            loop {
                clock.sleep(UPDATE_EVERY).await;
                station.write().catch_up();
                saved.tell();
            }
        }
    });

    game
}

pub fn use_game() -> GameState {
    use_context()
}
