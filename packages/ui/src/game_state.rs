use std::{sync::Arc, time::Duration};

use dioxus::prelude::*;
use game::{Absence, Action, Event, Refusal, View};
use session::{Clock, CopiedStation, CopiedStationError, NewerSave, Session};

use crate::storage::use_storage;
use crate::wait::use_wait;

/// How often the station catches up with the clock.
const UPDATE_EVERY: Duration = Duration::from_millis(250);

/// The station being played, shared with every region of the screen.
#[derive(Clone, Copy, PartialEq)]
pub struct GameState {
    /// The signal tells components about changes. The session itself is shared with saving, which
    /// must still reach it when signals are stalled or gone.
    session: Signal<Arc<Session>>,
    view: Memo<View>,
    absence: Memo<Option<Absence>>,
    notice: Memo<Option<String>>,
}

impl GameState {
    /// What the player can know now. Reading it subscribes the component to changes.
    pub fn view(&self) -> ReadableRef<'_, Memo<View>> {
        self.view.read()
    }

    pub fn apply(mut self, action: Action) -> Result<(), Refusal> {
        self.session.write().apply(action)
    }

    /// Runs the station for the time that has passed.
    pub fn catch_up(mut self) {
        self.session.write().catch_up();
    }

    pub fn advance(mut self, elapsed: Duration) {
        self.session.write().advance(elapsed);
    }

    /// Whether an action is allowed now. Reading it subscribes the component to changes.
    pub fn check(&self, action: Action) -> Result<(), Refusal> {
        self.session.read().check(action)
    }

    /// What the player needs to be told about their save, until they dismiss it.
    pub fn notice(&self) -> Option<String> {
        self.notice.read().clone()
    }

    pub fn dismiss_notice(mut self) {
        self.session.write().dismiss_notice();
    }

    /// What the station did while the player was away, until they dismiss it.
    pub fn absence(&self) -> Option<Absence> {
        self.absence.read().clone()
    }

    pub fn dismiss_absence(mut self) {
        self.session.write().dismiss_absence();
    }

    /// What has happened since this was last called, which only the sound may do: each event is
    /// reported once. Calling it subscribes the component to changes.
    pub fn take_events(&self) -> Vec<Event> {
        self.session.read().take_events()
    }

    /// How long the game has been open, with any time that the computer was asleep. It changes all
    /// the time, so reading it subscribes to nothing.
    pub fn open_for(&self) -> Duration {
        self.session.peek().open_for()
    }

    /// Replaces the station and its save with a new one.
    pub fn start_over(mut self) {
        self.session.write().start_over();
    }

    /// The station as text, for the player to take to another device.
    pub fn copy_station(&self) -> String {
        self.session.peek().copy_station()
    }

    /// The station in text that the player pasted. It changes nothing.
    pub fn read_copied(&self, text: &str) -> Result<CopiedStation, CopiedStationError> {
        self.session.peek().read_copied(text)
    }

    /// Replaces the station and its save with a copied one.
    pub fn replace_station(mut self, copied: CopiedStation) {
        self.session.write().replace_station(copied);
    }

    /// A name to suggest for the station that this one launches.
    pub fn name_to_suggest(&self) -> &'static str {
        self.session.peek().name_to_suggest()
    }
}

/// Resumes the saved station or starts a new one, unless the save is from a newer version.
/// `start_clock` is called once, as the game opens.
pub fn use_session<C: Clock + 'static>(
    start_clock: fn() -> C,
) -> Result<Signal<Arc<Session>>, NewerSave> {
    let storage = use_storage();
    use_hook(|| Session::open(storage, Arc::new(start_clock())).map(Signal::new))
}

/// Keeps the station running and shares it with the components below.
pub fn use_game_provider(session: Signal<Arc<Session>>) -> GameState {
    let wait = use_wait();
    let view = use_memo(move || session.read().view());
    let absence = use_memo(move || session.read().absence());
    let notice = use_memo(move || session.read().notice());
    let game = use_context_provider(|| GameState {
        session,
        view,
        absence,
        notice,
    });

    use_future(move || {
        let wait = wait.clone();
        async move {
            loop {
                wait(UPDATE_EVERY).await;
                game.catch_up();
            }
        }
    });

    game
}

pub fn use_game() -> GameState {
    use_context()
}
