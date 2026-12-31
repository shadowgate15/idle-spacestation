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

/// The dialog on screen, with what it says. It holds that itself, so that the screen can't be
/// blocked by a dialog with nothing in it.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    Absence(Absence),
    Automation(AutomationView),
    ClosingScreen(Launch),
}

/// Which dialog shows, shared with every region of the screen.
#[derive(Clone, Copy)]
pub struct Dialogs {
    /// The one the player has open. It stays open while an absence is told in its place.
    opened: Signal<Option<Openable>>,
    shown: Memo<Option<Shown>>,
    dismiss_absence: Callback,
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

    /// Closes the dialog that shows. One that waited behind an absence comes back.
    pub fn close(mut self) {
        let is_absence = matches!(*self.shown.peek(), Some(Shown::Absence(_)));
        if is_absence {
            self.dismiss_absence.call(());
        } else {
            self.opened.set(None);
        }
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
    let dialogs = use_dialogs_of(
        move || game.absence(),
        move |dialog| dialog.content(&game.view()),
        move || game.dismiss_absence(),
    );
    use_context_provider(|| dialogs)
}

pub fn use_dialogs() -> Dialogs {
    use_context()
}

/// The dialogs of whatever says these things, so that tests need no station.
fn use_dialogs_of(
    absence: impl Fn() -> Option<Absence> + 'static,
    content: impl Fn(Openable) -> Option<Shown> + 'static,
    mut dismiss_absence: impl FnMut() + 'static,
) -> Dialogs {
    let opened = use_signal(|| None::<Openable>);
    let dialogs = Dialogs {
        opened,
        // The news comes first. The dialog that was open comes back after it.
        shown: use_memo(move || {
            absence()
                .map(Shown::Absence)
                .or_else(|| opened().and_then(&content))
        }),
        dismiss_absence: use_callback(move |()| dismiss_absence()),
        screen: use_signal(|| None),
        openers: use_signal(BTreeMap::new),
        close_button: use_signal(|| None),
    };
    use_focus_return(dialogs);
    dialogs
}

/// Where the focus goes once no dialog shows.
#[derive(Clone, Copy)]
enum FocusAfter {
    /// The focus may have been anywhere before the player went away, so they start from the top.
    Absence,
    Opened(Openable),
}

/// Puts the focus back once no dialog shows. A dialog that takes another's place takes the focus
/// itself.
fn use_focus_return(dialogs: Dialogs) {
    let mut last_shown = use_signal(|| None::<FocusAfter>);
    // An effect runs once the screen is updated. Until then nothing behind the dialog can have the
    // focus.
    use_effect(move || {
        let shows = match &*dialogs.shown.read() {
            None => None,
            Some(Shown::Absence(_)) => Some(FocusAfter::Absence),
            Some(_) => (*dialogs.opened.peek()).map(FocusAfter::Opened),
        };
        let closed = last_shown.replace(shows);
        if shows.is_some() {
            return;
        }
        match closed {
            None => {}
            Some(FocusAfter::Absence) => focus(dialogs.screen.peek().clone()),
            Some(FocusAfter::Opened(dialog)) => {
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
    let last_control = dialogs.close_button;
    let first_control = first_control.unwrap_or(last_control);

    rsx! {
        document::Stylesheet { href: DIALOG_CSS }

        div {
            class: "dialog-backdrop",
            onkeydown: move |event| {
                if event.key() == Key::Escape {
                    dialogs.close();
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

    rsx! {
        document::Stylesheet { href: SMALL_BUTTON_CSS }

        button {
            class: "small-button",
            r#type: "button",
            onmounted: move |event| dialogs.close_button.set(Some(event.data())),
            onclick: move |_| dialogs.close(),
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// Two dialogs that have something to say from the start, and an absence that can be set.
    #[component]
    fn Screen() -> Element {
        let mut absence = use_signal(|| None::<Absence>);
        let is_launched = use_signal(|| true);
        let dialogs = use_dialogs_of(
            move || absence.read().clone(),
            move |dialog| match dialog {
                Openable::Automation => Some(automation()),
                Openable::ClosingScreen => is_launched().then(closing_screen),
            },
            move || absence.set(None),
        );
        use_hook(|| {
            provide_context(Player {
                dialogs,
                absence,
                is_launched,
            })
        });
        rsx! {}
    }

    #[derive(Clone, Copy)]
    struct Player {
        dialogs: Dialogs,
        absence: Signal<Option<Absence>>,
        is_launched: Signal<bool>,
    }

    impl Player {
        fn goes_away_for(mut self, minutes: u64) {
            self.absence.set(Some(away_for(minutes)));
        }

        #[track_caller]
        fn sees(self, dialog: Shown) {
            assert_eq!(*self.dialogs.shown.read(), Some(dialog));
            assert!(self.dialogs.is_screen_blocked());
        }

        #[track_caller]
        fn sees_only_the_screen(self) {
            assert_eq!(*self.dialogs.shown.read(), None);
            assert!(!self.dialogs.is_screen_blocked());
        }
    }

    fn play(game: impl FnOnce(Player)) {
        let mut dom = VirtualDom::new(Screen);
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || game(consume_context()));
    }

    fn away_for(minutes: u64) -> Absence {
        Absence {
            lasted: Duration::from_secs(minutes * 60),
            materials_made: 0.0,
            crew_arrived: 0,
            stage_finished: None,
        }
    }

    fn automation() -> Shown {
        Shown::Automation(AutomationView::Bought {
            is_on: true,
            order: Vec::new(),
        })
    }

    fn closing_screen() -> Shown {
        Shown::ClosingScreen(Launch {
            name: "Patient Lantern".to_string(),
            lasted: None,
            materials_made: None,
            upgrades: 0,
            crew: 0,
        })
    }

    #[test]
    fn the_screen_is_blocked_only_while_the_opened_dialog_shows() {
        play(|player| {
            player.sees_only_the_screen();
            player.dialogs.open(Openable::Automation);
            player.sees(automation());
            player.dialogs.close();
            player.sees_only_the_screen();
            player.dialogs.open(Openable::ClosingScreen);
            player.sees(closing_screen());
        });
    }

    #[test]
    fn an_absence_shows_by_itself_and_closes_to_the_screen() {
        play(|player| {
            player.goes_away_for(10);
            player.sees(Shown::Absence(away_for(10)));
            player.goes_away_for(60);
            player.sees(Shown::Absence(away_for(60)));
            player.dialogs.close();
            player.sees_only_the_screen();
        });
    }

    #[test]
    fn a_dialog_with_nothing_to_say_neither_shows_nor_blocks_the_screen() {
        play(|mut player| {
            player.is_launched.set(false);
            player.dialogs.open(Openable::ClosingScreen);
            player.sees_only_the_screen();
        });
    }

    #[test]
    fn an_absence_comes_before_the_open_dialog_which_returns_after_it() {
        for (dialog, shown) in [
            (Openable::Automation, automation()),
            (Openable::ClosingScreen, closing_screen()),
        ] {
            play(|player| {
                player.dialogs.open(dialog);
                player.goes_away_for(10);
                player.sees(Shown::Absence(away_for(10)));
                player.dialogs.close();
                player.sees(shown);
                player.dialogs.close();
                player.sees_only_the_screen();
            });
        }
    }
}
