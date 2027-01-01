//! Dialogs: boxes over the middle of the screen that have to be closed before anything behind them
//! can be used. Only one shows at a time. This decides which, blocks the rest of the screen while
//! it does, and puts the focus back afterwards. The station keeps running behind it.
//!
//! To add one, name it in [`Openable`] and [`Shown`], and the compiler asks for the rest: when there
//! is something to say in it, and the component that says it. That component is a [`Dialog`] with a
//! [`CloseButton`], and a [`DialogButton`] opens it.

use std::{collections::BTreeMap, rc::Rc};

use dioxus::prelude::*;
use game::{Absence, AutomationView, ConstructionView, Launch, View};

use crate::absence::AbsenceDialog;
use crate::automation::AutomationDialog;
use crate::focus::{focus, Mounted};
use crate::game_state::GameState;
use crate::launch::ClosingScreen;

const DIALOG_CSS: Asset = asset!("/assets/styling/dialog.css");
const SMALL_BUTTON_CSS: Asset = asset!("/assets/styling/small_button.css");

/// A dialog that the player opens. An absence isn't one, because it comes by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Openable {
    Automation,
    ClosingScreen,
}

impl Openable {
    /// What it would say now, or `None` while there is nothing to say.
    fn content(self, view: &View) -> Option<Shown> {
        match self {
            Openable::Automation => view.automation.clone().map(Shown::Automation),
            Openable::ClosingScreen => match &view.construction {
                Some(ConstructionView::Launched(launch)) => {
                    Some(Shown::ClosingScreen(launch.clone()))
                }
                _ => None,
            },
        }
    }
}

/// Which dialog one is, whatever it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    Absence,
    Opened(Openable),
}

/// The dialog on screen, with what it says. It holds that itself, so that the screen can't be
/// blocked by a dialog with nothing in it.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    Absence(Absence),
    Automation(AutomationView),
    ClosingScreen(Launch),
}

impl Shown {
    fn name(&self) -> Name {
        match self {
            Shown::Absence(_) => Name::Absence,
            Shown::Automation(_) => Name::Opened(Openable::Automation),
            Shown::ClosingScreen(_) => Name::Opened(Openable::ClosingScreen),
        }
    }
}

/// Which dialog shows, shared with every region of the screen.
#[derive(Clone, Copy)]
pub struct Dialogs {
    game: GameState,
    /// The one the player has open. It stays open while an absence is told in its place.
    opened: Signal<Option<Openable>>,
    shown: Memo<Option<Shown>>,
    /// The screen behind, and the button that opens each dialog.
    screen: Signal<Mounted>,
    openers: Signal<BTreeMap<Openable, Rc<MountedData>>>,
    /// The close button of the dialog that shows.
    close_button: Signal<Mounted>,
}

impl Dialogs {
    pub fn open(mut self, dialog: Openable) {
        self.opened.set(Some(dialog));
    }

    /// Closes this dialog. One that waited behind an absence comes back.
    ///
    /// It does nothing if another dialog has taken its place, such as an absence that came just as
    /// the player pressed Escape, which would otherwise go before they saw it.
    fn close(mut self, dialog: Name) {
        if self.showing() != Some(dialog) {
            return;
        }
        match dialog {
            Name::Absence => self.game.dismiss_absence(),
            Name::Opened(_) => self.opened.set(None),
        }
    }

    /// The dialog that shows, without subscribing to changes.
    fn showing(&self) -> Option<Name> {
        self.shown.peek().as_ref().map(Shown::name)
    }

    /// Whether the rest of the screen is out of use, which is only while a dialog shows. Reading it
    /// subscribes the component to changes.
    pub fn is_screen_blocked(&self) -> bool {
        self.shown.read().is_some()
    }

    /// Says which element is the screen behind, where the focus goes after an absence.
    pub fn set_screen(mut self, screen: MountedEvent) {
        self.screen.set(Some(screen.data()));
    }
}

/// Shares the dialogs with the components below. Show them with [`ShownDialog`].
pub fn use_dialogs_provider(game: GameState) -> Dialogs {
    let opened = use_signal(|| None::<Openable>);
    let dialogs = Dialogs {
        game,
        opened,
        // The news comes first. The dialog that was open comes back after it.
        shown: use_memo(move || {
            game.absence()
                .map(Shown::Absence)
                .or_else(|| opened().and_then(|dialog| dialog.content(&game.view())))
        }),
        screen: use_signal(|| None),
        openers: use_signal(BTreeMap::new),
        close_button: use_signal(|| None),
    };
    use_focus_return(dialogs);
    use_context_provider(|| dialogs)
}

pub fn use_dialogs() -> Dialogs {
    use_context()
}

/// The dialog that a component is inside, which is the one that shows as the component appears.
fn use_dialog_around() -> Option<Name> {
    let dialogs = use_dialogs();
    use_hook(|| dialogs.showing())
}

/// Puts the focus back once no dialog shows. A dialog that takes another's place takes the focus
/// itself.
fn use_focus_return(dialogs: Dialogs) {
    let mut last_shown = use_signal(|| None::<Name>);
    // An effect runs once the screen is updated. Until then nothing behind the dialog can have the
    // focus.
    use_effect(move || {
        let shows = dialogs.shown.read().as_ref().map(Shown::name);
        let closed = last_shown.replace(shows);
        if shows.is_some() {
            return;
        }
        match closed {
            None => {}
            // The focus may have been anywhere before the player went away, so they start from the top.
            Some(Name::Absence) => focus(dialogs.screen.peek().clone()),
            Some(Name::Opened(dialog)) => {
                focus(dialogs.openers.peek().get(&dialog).cloned());
            }
        }
    });
}

/// The dialog that shows now, if any.
#[component]
pub fn ShownDialog() -> Element {
    let shown = use_dialogs().shown.read().clone();

    match shown {
        None => rsx! {},
        Some(Shown::Absence(absence)) => rsx! {
            AbsenceDialog { absence }
        },
        Some(Shown::Automation(automation)) => rsx! {
            AutomationDialog { automation }
        },
        Some(Shown::ClosingScreen(launch)) => rsx! {
            ClosingScreen { launch }
        },
    }
}

/// Opens a dialog, and has the focus once that is closed, even if something else opened it. Each
/// dialog has only one of these.
#[component]
pub fn DialogButton(opens: Openable, class: &'static str, children: Element) -> Element {
    let mut dialogs = use_dialogs();

    rsx! {
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        button {
            class: "small-button {class}",
            r#type: "button",
            "aria-haspopup": "dialog",
            onmounted: move |event| {
                dialogs.openers.write().insert(opens, event.data());
            },
            onclick: move |_| dialogs.open(opens),
            {children}
        }
    }
}

/// The box that a dialog is in. It takes the focus when it appears and keeps it inside, and Escape
/// closes it.
#[component]
pub fn Dialog(
    /// The id of the heading that names it.
    labelled_by: &'static str,
    /// The first control inside, if there is one before the close button. Tab goes round between
    /// the two.
    first_control: Option<Signal<Mounted>>,
    /// Ends with a [`CloseButton`].
    children: Element,
) -> Element {
    let dialogs = use_dialogs();
    let this = use_dialog_around();
    let last_control = dialogs.close_button;
    let first_control = first_control.unwrap_or(last_control);

    rsx! {
        document::Stylesheet { href: DIALOG_CSS }

        div {
            class: "dialog-backdrop",
            onkeydown: move |event| {
                if let (Key::Escape, Some(this)) = (event.key(), this) {
                    dialogs.close(this);
                }
            },
            // Pressing on the backdrop would otherwise take the focus out of the dialog.
            onmousedown: move |event| event.prevent_default(),
            // Tab reaches these only on its way out of the dialog, and is sent round to the other end.
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(last_control()),
            }
            section {
                class: "dialog",
                role: "dialog",
                "aria-modal": true,
                "aria-labelledby": labelled_by,
                tabindex: -1,
                onmounted: move |event| focus(Some(event.data())),
                onmousedown: move |event| event.stop_propagation(),
                {children}
            }
            div {
                tabindex: 0,
                "aria-hidden": true,
                onfocus: move |_| focus(first_control()),
            }
        }
    }
}

/// Closes the dialog it is in, as its last control.
#[component]
pub fn CloseButton(children: Element) -> Element {
    let mut dialogs = use_dialogs();
    let this = use_dialog_around();

    rsx! {
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        button {
            class: "small-button",
            r#type: "button",
            onmounted: move |event| dialogs.close_button.set(Some(event.data())),
            onclick: move |_| {
                if let Some(this) = this {
                    dialogs.close(this);
                }
            },
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{any::Any, cell::Cell, time::Duration};

    use serde_json::{json, Value};
    use session::{Clock, Moment, Storage, StorageError, StorageKey};

    use super::*;
    use crate::game_state::{use_game_provider, use_session};
    use crate::storage::use_storage_provider;
    use crate::wait::use_wait_provider;

    const AUTOMATION: Name = Name::Opened(Openable::Automation);
    const CLOSING_SCREEN: Name = Name::Opened(Openable::ClosingScreen);

    /// Long enough to be told about.
    const AN_ABSENCE: Duration = Duration::from_secs(60 * 60);

    thread_local! {
        /// What the calendar shows. Each test runs on a thread of its own.
        static CALENDAR: Cell<Duration> = const { Cell::new(Duration::ZERO) };
    }

    struct PretendClock;

    impl Clock for PretendClock {
        fn now(&self) -> Moment {
            Moment {
                timer: Duration::ZERO,
                calendar: CALENDAR.get(),
            }
        }
    }

    /// Holds a save to start from, and keeps nothing.
    struct Saved(String);

    impl Storage for Saved {
        fn load(&self, _: StorageKey) -> Result<Option<String>, StorageError> {
            Ok(Some(self.0.clone()))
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

    /// The game with only its dialogs on screen.
    #[component]
    fn Screen(save: String) -> Element {
        use_storage_provider(Saved(save));
        // The tests say when the station catches up.
        use_wait_provider(|_| std::future::pending());
        let session = use_session(|| PretendClock).expect("the save is from this version");
        let game = use_game_provider(session);
        use_dialogs_provider(game);

        rsx! {
            ShownDialog {}
        }
    }

    struct Player(VirtualDom);

    impl Player {
        /// Opens the game on a station that has automation but has launched nothing.
        fn new() -> Self {
            Self::with_save(|_| {})
        }

        fn after_a_launch() -> Self {
            Self::with_save(|station| {
                station["services"]["Construction"] = json!("ShutDown");
                station["construction"] = json!({
                    "stages_finished": game::Stage::ALL.len(),
                    "worked": null,
                    "launch": {
                        "name": "Patient Lantern",
                        "lasted": null,
                        "materials_made": null,
                        "upgrades": 0,
                        "crew": 0,
                    },
                });
                station["log"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!("Launched"));
            })
        }

        fn with_save(change: impl FnOnce(&mut Value)) -> Self {
            let mut save: Value =
                serde_json::from_str(&game::Station::new("Long Patience").save()).unwrap();
            let station = &mut save["station"];
            station["automation"] = json!({
                "Bought": { "is_on": true, "order": ["LifeSupport", "Cooling", "Fabrication"] },
            });
            station["log"] = json!(["Woke", "FirstFullBalance"]);
            change(station);
            let save = save.to_string();
            assert!(game::Station::load(&save).is_ok());

            let mut dom = VirtualDom::new_with_props(Screen, ScreenProps { save });
            dom.rebuild_in_place();
            Self(dom)
        }

        fn does(&mut self, action: impl FnOnce(Dialogs)) {
            let shown_dialog = ScopeId(ScopeId::APP.0 + 1);
            self.0.in_scope(shown_dialog, || action(use_dialogs()));
            self.0.process_events();
            self.0.render_immediate(&mut dioxus::core::NoOpMutations);
        }

        fn opens(&mut self, dialog: Openable) {
            self.does(|dialogs| dialogs.open(dialog));
        }

        fn closes(&mut self, dialog: Name) {
            self.does(|dialogs| dialogs.close(dialog));
        }

        fn is_away(&mut self) {
            CALENDAR.set(CALENDAR.get() + AN_ABSENCE);
            self.does(|dialogs| dialogs.game.catch_up());
        }

        /// Sees only this dialog, by the id of its heading, or none of them.
        #[track_caller]
        fn sees(&mut self, heading: Option<&str>) {
            let page = dioxus_ssr::render(&self.0);
            let headings: Vec<&str> = page
                .split("aria-labelledby=\"")
                .skip(1)
                .filter_map(|rest| rest.split('"').next())
                .collect();
            assert_eq!(headings, Vec::from_iter(heading));
            self.does(|dialogs| assert_eq!(dialogs.is_screen_blocked(), heading.is_some()));
        }
    }

    const ABSENCE_HEADING: Option<&str> = Some("absence-title");
    const AUTOMATION_HEADING: Option<&str> = Some("automation-title");
    const CLOSING_HEADING: Option<&str> = Some("closing-title");

    #[test]
    fn the_screen_is_blocked_only_while_the_opened_dialog_shows() {
        let mut player = Player::after_a_launch();
        player.sees(None);
        player.opens(Openable::Automation);
        player.sees(AUTOMATION_HEADING);
        player.closes(AUTOMATION);
        player.sees(None);
        player.opens(Openable::ClosingScreen);
        player.sees(CLOSING_HEADING);
        player.closes(CLOSING_SCREEN);
        player.sees(None);
    }

    #[test]
    fn an_absence_shows_by_itself_and_closes_to_the_screen() {
        let mut player = Player::new();
        player.is_away();
        player.sees(ABSENCE_HEADING);
        player.is_away();
        player.sees(ABSENCE_HEADING);
        player.closes(Name::Absence);
        player.sees(None);
    }

    #[test]
    fn a_dialog_with_nothing_to_say_neither_shows_nor_blocks_the_screen() {
        let mut player = Player::new();
        player.opens(Openable::ClosingScreen);
        player.sees(None);
    }

    #[test]
    fn an_absence_comes_before_the_open_dialog_which_returns_after_it() {
        for (dialog, heading) in [
            (Openable::Automation, AUTOMATION_HEADING),
            (Openable::ClosingScreen, CLOSING_HEADING),
        ] {
            let mut player = Player::after_a_launch();
            player.opens(dialog);
            player.is_away();
            player.sees(ABSENCE_HEADING);
            player.closes(Name::Absence);
            player.sees(heading);
            player.closes(Name::Opened(dialog));
            player.sees(None);
        }
    }

    #[test]
    fn closing_a_dialog_that_an_absence_has_replaced_leaves_the_absence_to_be_seen() {
        let mut player = Player::new();
        player.opens(Openable::Automation);
        player.is_away();
        player.closes(AUTOMATION);
        player.sees(ABSENCE_HEADING);
        player.closes(Name::Absence);
        player.sees(AUTOMATION_HEADING);
    }
}
