//! Keeping the station from one sitting to the next, and saying so when that goes wrong.

mod common;

use std::time::Duration;

use game::{Action, Service, Station};
use session::NewerSave;

use common::{Computer, Trouble};

const OUT_OF_REACH: &str =
    "I can't reach the place my save is kept. This is another station, and it won't be saved.";
const NOT_SAVING: &str =
    "I can't save. I will keep trying, but if you close me now, anything since my last save is lost.";
const TAKEN_OVER: &str =
    "A newer copy of me is open, and it has my save. Nothing that happens here is saved any more.";
const DAMAGED: &str =
    "My save is damaged and I can't read it. I have kept a copy and started over as a new station.";
const INCOMPATIBLE: &str =
    "My save is from another version of me. I have kept a copy and started over as a new station.";

/// A computer on which a station of this name was played and saved.
fn computer_with_station(name: &str) -> Computer {
    let computer = Computer::new();
    let game = computer.open_game();
    game.rename(name);
    game.save();
    computer
}

/// The name of the station that would be resumed.
fn saved_name(computer: &Computer) -> String {
    let text = computer.saved().expect("something is saved");
    Station::load(&text).unwrap().view().name
}

#[test]
fn a_new_station_is_saved_as_soon_as_it_wakes() {
    let computer = Computer::new();

    let game = computer.open_game();

    assert_eq!(saved_name(&computer), game.name());
    assert_eq!(game.session.notice(), None);
}

#[test]
fn a_station_is_resumed_as_it_was_left() {
    let computer = Computer::new();
    let left = computer.open_game();
    left.rename("Left Alone");
    left.session
        .apply(Action::BringOnline {
            service: Service::Fabrication,
        })
        .unwrap();
    left.save();

    let resumed = computer.open_game();

    assert_eq!(resumed.session.view(), left.session.view());
    assert_eq!(resumed.session.notice(), None);
    assert_eq!(resumed.session.absence(), None);
}

#[test]
fn a_save_from_another_thread_catches_up_without_the_interface() {
    let computer = Computer::new();
    let game = computer.open_game();
    for action in [
        Action::BringOnline {
            service: Service::Fabrication,
        },
        Action::AssignCrew {
            service: Service::Fabrication,
            count: 1,
        },
    ] {
        game.session.apply(action).unwrap();
    }
    let before = game.session.view().materials.stock;

    computer.wait(Duration::from_secs(60));
    game.save_from_another_thread();

    let saved = Station::load(&computer.saved().unwrap()).unwrap().view();
    assert!(saved.materials.stock > before);
    assert_eq!(saved, game.session.view());
}

#[test]
fn the_newer_of_two_copies_keeps_the_save_and_the_older_says_so() {
    let computer = computer_with_station("Shared");
    let older = computer.open_game();
    let newer = computer.open_game();
    newer.rename("Newer");
    newer.save();
    older.rename("Older");

    older.save();
    newer.save();
    older.save();

    assert_eq!(saved_name(&computer), "Newer");
    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
    assert_eq!(newer.session.notice(), None);
}

#[test]
fn a_newer_copy_takes_the_save_even_if_nothing_has_changed_since() {
    let computer = computer_with_station("Shared");
    let older = computer.open_game();
    let _newer = computer.open_game();

    older.save();

    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
}

#[test]
fn a_copy_that_was_taken_over_never_saves_again() {
    let computer = computer_with_station("Shared");
    let older = computer.open_game();
    let _newer = computer.open_game();
    older.save();

    computer.put_save(None);
    older.save();

    assert_eq!(computer.saved(), None);
    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
}

#[test]
fn a_save_that_is_cleared_away_is_written_again() {
    let computer = computer_with_station("Persistent");
    let game = computer.open_game();
    computer.put_save(None);

    game.save();

    assert_eq!(saved_name(&computer), "Persistent");
    assert_eq!(game.session.notice(), None);
}

#[test]
fn the_player_is_told_when_saving_fails_until_it_works_again() {
    let computer = computer_with_station("Before");
    let game = computer.open_game();
    game.rename("After");

    computer.set_trouble(Trouble::CannotWrite);
    game.save();
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));
    assert_eq!(saved_name(&computer), "Before");

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(game.session.notice(), None);
    assert_eq!(saved_name(&computer), "After");
}

#[test]
fn a_game_that_cannot_save_from_the_start_says_so_until_it_can() {
    let computer = computer_with_station("Before");
    computer.set_trouble(Trouble::CannotWrite);
    let game = computer.open_game();
    assert_eq!(game.name(), "Before");
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));

    computer.set_trouble(Trouble::None);
    game.rename("After");
    game.save();

    assert_eq!(game.session.notice(), None);
    assert_eq!(saved_name(&computer), "After");
}

#[test]
fn a_dismissed_notice_stays_away_until_saving_fails_anew() {
    let computer = Computer::new();
    let game = computer.open_game();
    computer.set_trouble(Trouble::CannotWrite);
    game.save();
    assert!(game.session.notice().is_some());

    game.session.dismiss_notice();
    game.save();
    assert_eq!(game.session.notice(), None);

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(game.session.notice(), None);
    computer.set_trouble(Trouble::CannotWrite);
    game.save();
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));
}

#[test]
fn a_save_goes_unreplaced_while_nobody_can_tell_whose_it_is() {
    let computer = computer_with_station("Before");
    let game = computer.open_game();
    game.rename("After");

    computer.set_trouble(Trouble::CannotRead);
    game.save();
    assert_eq!(saved_name(&computer), "Before");
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(saved_name(&computer), "After");
}

#[test]
fn a_save_out_of_reach_is_never_replaced_even_once_it_can_be_reached() {
    let computer = computer_with_station("Out There");
    computer.set_trouble(Trouble::CannotRead);
    let game = computer.open_game();
    assert_ne!(game.name(), "Out There");
    assert_eq!(game.session.notice().as_deref(), Some(OUT_OF_REACH));

    game.save();
    computer.set_trouble(Trouble::None);
    game.save();

    assert_eq!(game.session.notice().as_deref(), Some(OUT_OF_REACH));
    assert_eq!(computer.open_game().name(), "Out There");
}

#[test]
fn a_save_that_cannot_be_used_gives_way_to_a_new_station_that_says_why() {
    let whole = computer_with_station("Lost").saved().unwrap();
    let half = &whole[..whole.len() / 2];

    for (text, reason) in [(half, DAMAGED), (r#"{"version":0}"#, INCOMPATIBLE)] {
        let computer = Computer::with_save(text);

        let game = computer.open_game();
        game.save();

        assert_eq!(game.session.notice().as_deref(), Some(reason));
        assert_ne!(game.name(), "Lost");
        assert_eq!(saved_name(&computer), game.name());
        assert_eq!(computer.open_game().session.notice(), None);
        assert_eq!(computer.set_aside(), [text]);
    }
}

#[test]
fn a_damaged_save_is_not_replaced_until_a_copy_of_it_is_kept() {
    let computer = Computer::with_save("not a save");
    computer.set_trouble(Trouble::CannotWrite);

    let game = computer.open_game();
    assert_eq!(computer.saved().as_deref(), Some("not a save"));
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(computer.set_aside(), ["not a save"]);
    // Only now is there a copy to speak of.
    assert_eq!(game.session.notice().as_deref(), Some(DAMAGED));
    game.session.dismiss_notice();
    assert_eq!(game.session.notice(), None);
    assert_eq!(saved_name(&computer), game.name());
}

#[test]
fn a_save_that_can_be_used_is_not_set_aside() {
    let computer = computer_with_station("Whole");

    let game = computer.open_game();
    game.session.start_over();

    assert!(computer.set_aside().is_empty());
}

/// A save in a form that only a later version of the game knows.
const NEWER_SAVE: &str = r#"{"version":9999,"stations":["Ahead"]}"#;

#[test]
fn a_save_from_a_newer_version_is_left_as_it_is_and_nothing_is_opened() {
    let computer = Computer::with_save(NEWER_SAVE);

    for _ in 0..2 {
        assert!(matches!(computer.try_to_open_game(), Err(NewerSave)));
    }

    assert_eq!(computer.saved().as_deref(), Some(NEWER_SAVE));
}

#[test]
fn a_game_yet_to_save_leaves_the_save_to_a_newer_version_opened_meanwhile() {
    let computer = computer_with_station("Shared");
    computer.set_trouble(Trouble::CannotWrite);
    let older = computer.open_game();
    computer.set_trouble(Trouble::None);
    computer.put_save(Some(NEWER_SAVE));

    older.save();
    older.session.start_over();

    assert_eq!(computer.saved().as_deref(), Some(NEWER_SAVE));
    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
}

#[test]
fn starting_over_replaces_the_save_at_once() {
    let computer = computer_with_station("Old");
    let game = computer.open_game();

    game.session.start_over();

    assert_ne!(game.name(), "Old");
    assert_eq!(saved_name(&computer), game.name());
    assert_eq!(game.session.notice(), None);
}

#[test]
fn starting_over_takes_back_what_was_said_about_the_last_save() {
    let computer = Computer::with_save("not a save");
    let game = computer.open_game();
    assert_eq!(game.session.notice().as_deref(), Some(DAMAGED));

    game.session.start_over();

    assert_eq!(game.session.notice(), None);
}

#[test]
fn starting_over_replaces_the_save_even_if_saving_was_failing_before() {
    let computer = computer_with_station("Old");
    let game = computer.open_game();
    computer.set_trouble(Trouble::CannotWrite);
    game.save();
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));
    computer.set_trouble(Trouble::None);

    game.session.start_over();

    assert_eq!(saved_name(&computer), game.name());
    assert_eq!(game.session.notice(), None);
}

#[test]
fn starting_over_while_saving_fails_says_so_again_and_keeps_trying() {
    let computer = computer_with_station("Old");
    let game = computer.open_game();
    computer.set_trouble(Trouble::CannotWrite);
    game.save();
    assert!(game.session.notice().is_some());
    game.session.dismiss_notice();

    game.session.start_over();
    assert_eq!(game.session.notice().as_deref(), Some(NOT_SAVING));

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(saved_name(&computer), game.name());
    assert_eq!(game.session.notice(), None);
}

#[test]
fn starting_over_leaves_a_save_out_of_reach_alone_and_says_so_again() {
    let computer = computer_with_station("Out There");
    computer.set_trouble(Trouble::CannotRead);
    let game = computer.open_game();
    assert!(game.session.notice().is_some());
    game.session.dismiss_notice();
    computer.set_trouble(Trouble::None);

    game.session.start_over();
    game.save();

    assert_eq!(saved_name(&computer), "Out There");
    assert_eq!(game.session.notice().as_deref(), Some(OUT_OF_REACH));
}

#[test]
fn starting_over_leaves_a_newer_copys_save_alone_and_says_so_again() {
    let computer = computer_with_station("Shared");
    let older = computer.open_game();
    let newer = computer.open_game();
    newer.rename("Newer");
    newer.save();
    older.save();
    assert!(older.session.notice().is_some());
    older.session.dismiss_notice();

    older.session.start_over();
    older.save();

    assert_ne!(older.name(), "Shared");
    assert_eq!(saved_name(&computer), "Newer");
    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
}

#[test]
fn starting_over_leaves_the_save_to_a_newer_copy_not_yet_noticed() {
    let computer = computer_with_station("Shared");
    let older = computer.open_game();
    let _newer = computer.open_game();

    older.session.start_over();

    assert_eq!(saved_name(&computer), "Shared");
    assert_eq!(older.session.notice().as_deref(), Some(TAKEN_OVER));
}
