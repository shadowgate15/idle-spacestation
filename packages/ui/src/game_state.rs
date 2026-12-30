use std::{cell::RefCell, rc::Rc, time::Duration};

use dioxus::prelude::*;
use game::{Action, Refusal, Station, View};

use crate::clock::use_clock;
use crate::saving::{new_station, use_saved_station};

/// How often the station catches up with the clock.
const UPDATE_EVERY: Duration = Duration::from_millis(250);

/// The station being played, shared with every region of the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct GameState {
    /// The signal tells components about changes. The station itself is shared with saving, which
    /// must still reach it when the app is closing and signals are gone.
    station: Signal<Rc<RefCell<Station>>>,
    view: Memo<View>,
    notice: Signal<Option<String>>,
    start_over: Callback,
}

impl GameState {
    /// What the player can know now. Reading it subscribes the component to changes.
    pub fn view(&self) -> ReadableRef<'_, Memo<View>> {
        self.view.read()
    }

    pub fn apply(mut self, action: Action) -> Result<(), Refusal> {
        self.station.write().borrow_mut().apply(action)
    }

    pub fn advance(mut self, elapsed: Duration) {
        self.station.write().borrow_mut().advance(elapsed);
    }

    /// Whether an action is allowed now. Reading it subscribes the component to changes.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.station.read().borrow().check(action)
    }

    /// What the player needs to be told about their save, until they dismiss it.
    pub fn notice(&self) -> Option<String> {
        self.notice.read().clone()
    }

    pub fn dismiss_notice(mut self) {
        self.notice.set(None);
    }

    /// Replaces the station and its save with a new one.
    pub fn start_over(self) {
        self.start_over.call(());
    }
}

/// Resumes the saved station or starts a new one, keeps it running and shares it with the components below.
pub fn use_game_provider() -> GameState {
    let saved = use_saved_station();
    let mut station = use_signal(|| saved.station);
    let view = use_memo(move || station.read().borrow().view());
    let notice = use_signal(|| saved.notice);
    let clock = use_clock();
    let start_over = use_callback({
        let clock = clock.clone();
        move |()| {
            // Time that has already passed belongs to the station being replaced.
            clock.take_elapsed();
            // Saving shares this same station, so every later save is of the new one.
            *station.write().borrow_mut() = new_station();
            (saved.save)();
        }
    });
    let game = use_context_provider(|| GameState {
        station,
        view,
        notice,
        start_over,
    });

    use_future(move || {
        let clock = clock.clone();
        async move {
            loop {
                clock.sleep(UPDATE_EVERY).await;
                game.advance(clock.take_elapsed());
            }
        }
    });

    game
}

pub fn use_game() -> GameState {
    use_context()
}
