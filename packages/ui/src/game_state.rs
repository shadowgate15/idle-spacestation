use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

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

/// The session of a game whose page may have to be opened again. Each page's components get the same
/// one, so that the new page carries on exactly where the last one was.
#[derive(Clone, Default)]
pub struct KeptSession(Rc<RefCell<Option<Arc<Session>>>>);

/// Keeps the session in `kept` from when the game first opens. Platforms whose page never has to be
/// opened again don't need it.
pub fn use_kept_session_provider(kept: KeptSession) {
    use_context_provider(|| kept);
}

/// Resumes the saved station or starts a new one, unless the save is from a newer version.
/// `start_clock` is called once, as the game opens.
pub fn use_session<C: Clock + 'static>(
    start_clock: fn() -> C,
) -> Result<Signal<Arc<Session>>, NewerSave> {
    let storage = use_storage();
    use_hook(|| {
        let kept = try_consume_context::<KeptSession>().unwrap_or_default();
        if let Some(session) = &*kept.0.borrow() {
            return Ok(Signal::new(session.clone()));
        }
        let session = Session::open(storage, Arc::new(start_clock()))?;
        *kept.0.borrow_mut() = Some(session.clone());
        Ok(Signal::new(session))
    })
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

#[cfg(test)]
mod tests {
    use std::{any::Any, cell::Cell};

    use session::{Moment, Storage, StorageError, StorageKey};

    use super::*;
    use crate::storage::use_storage_provider;
    use crate::wait::use_wait_provider;

    thread_local! {
        /// How often the save has been read. Each test runs on a thread of its own.
        static LOADED: Cell<u32> = const { Cell::new(0) };
    }

    struct StoppedClock;

    impl Clock for StoppedClock {
        fn now(&self) -> Moment {
            Moment {
                timer: Duration::ZERO,
                calendar: Duration::ZERO,
            }
        }
    }

    struct Empty;

    impl Storage for Empty {
        fn load(&self, _: StorageKey) -> Result<Option<String>, StorageError> {
            LOADED.set(LOADED.get() + 1);
            Ok(None)
        }

        fn save(&self, _: StorageKey, _: &str) -> Result<(), StorageError> {
            Ok(())
        }

        fn set_station_aside(&self, _: Duration) -> Result<(), StorageError> {
            Ok(())
        }

        fn lock(&self) -> Box<dyn Any> {
            Box::new(())
        }

        fn keep_saving(&self, _: Duration, _: Box<dyn Fn() + Send>) {}
    }

    #[component]
    fn Page() -> Element {
        use_kept_session_provider(use_hook(consume_context::<KeptSession>));
        use_storage_provider(Empty);
        use_wait_provider(|_| std::future::pending());
        let session = use_session(|| StoppedClock).expect("there is no save");
        use_game_provider(session);
        rsx! {}
    }

    #[test]
    fn a_page_opened_again_carries_on_with_the_same_session() {
        let kept = KeptSession::default();
        let open_page = || {
            let mut page = VirtualDom::new(Page).with_root_context(kept.clone());
            page.rebuild_in_place();
            page
        };
        let session = || kept.0.borrow().clone().expect("a page has opened the game");

        let first_page = open_page();
        let first = session();
        let loaded = LOADED.get();
        drop(first_page);
        let _second_page = open_page();

        assert!(Arc::ptr_eq(&first, &session()));
        assert_eq!(LOADED.get(), loaded);
    }
}
