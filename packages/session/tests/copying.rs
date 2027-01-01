//! Taking a station from one device to another as text.

mod common;

use std::time::Duration;

use game::{Action, Service};
use session::CopiedStationError;

use common::{Computer, Copy, Trouble};

const HOUR: Duration = Duration::from_secs(60 * 60);

/// A game in which one of the crew makes materials.
fn game_making_materials(computer: &Computer, name: &str) -> Copy {
    let game = computer.open_game();
    game.rename(name);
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
    game
}

fn paste(text: &str, into: &Copy) {
    let copied = into.session.read_copied(text).unwrap();
    into.session.replace_station(copied);
}

#[test]
fn a_copied_station_takes_the_place_of_another_and_its_save() {
    let phone = game_making_materials(&Computer::new(), "From the Phone");
    let computer = Computer::new();
    let game = computer.open_game();

    paste(&phone.session.copy_station(), &game);

    assert_eq!(game.session.view(), phone.session.view());
    assert_eq!(game.session.absence(), None);
    assert_eq!(game.session.notice(), None);
    assert_eq!(computer.open_game().name(), "From the Phone");
}

#[test]
fn reading_a_copied_station_says_what_it_is_and_changes_nothing() {
    let phone = game_making_materials(&Computer::new(), "From the Phone");
    let text = phone.session.copy_station();
    let computer = Computer::new();
    let game = computer.open_game();
    game.rename("Stays");
    computer.wait(HOUR);
    game.save();
    let (view, saved) = (game.session.view(), computer.saved());

    let copied = game.session.read_copied(&text).unwrap();

    assert_eq!(copied.view(), phone.session.view());
    assert_eq!(copied.copied_for(), HOUR);
    assert_eq!(game.session.view(), view);
    assert_eq!(computer.saved(), saved);
}

#[test]
fn the_time_since_copying_is_an_absence_until_the_station_is_put_in_place() {
    let phone = game_making_materials(&Computer::new(), "From the Phone");
    let text = phone.session.copy_station();
    let computer = Computer::new();
    let game = computer.open_game();

    computer.wait(HOUR);
    let copied = game.session.read_copied(&text).unwrap();
    computer.wait(HOUR);
    game.session.replace_station(copied);

    let absence = game.session.absence().expect("it is told");
    assert_eq!(absence.lasted, 2 * HOUR);
    assert!(absence.materials_made > 0.0);

    // None of it is lived through again.
    let stock = game.session.view().materials.stock;
    game.session.catch_up();
    assert_eq!(game.session.view().materials.stock, stock);
}

#[test]
fn a_station_copied_by_a_clock_that_is_ahead_misses_nothing() {
    let phone = game_making_materials(&Computer::new(), "From the Future");
    let text = phone.session.copy_station();
    let computer = Computer::new();
    computer.put_calendar_back(HOUR);
    let game = computer.open_game();

    paste(&text, &game);

    assert_eq!(game.session.view(), phone.session.view());
    assert_eq!(game.session.absence(), None);
}

#[test]
fn what_messages_and_emails_do_to_a_copied_station_does_no_harm() {
    let phone = game_making_materials(&Computer::new(), "Well Travelled");
    let text = phone.session.copy_station();
    let wrapped: Vec<&str> = text
        .as_bytes()
        .chunks(60)
        .map(|line| std::str::from_utf8(line).unwrap())
        .collect();
    let game = Computer::new().open_game();

    for sent in [
        format!("  {text}\r\n"),
        format!("Here’s my station [the good one]:\n{text}\nSent from my phone"),
        wrapped.join("\r\n"),
        format!("> {}", wrapped.join("\n> ")),
        wrapped.join("\u{200b}"),
        text.replace(' ', "\u{a0}"),
    ] {
        let copied = game.session.read_copied(&sent);
        assert_eq!(copied.expect(&sent).view().name, "Well Travelled");
    }
    assert!(text.chars().count() < 1000, "{text}");
}

#[test]
fn text_without_a_usable_station_says_what_is_wrong() {
    let phone = game_making_materials(&Computer::new(), "Lost");
    let text = phone.session.copy_station();
    let game = Computer::new().open_game();
    let problem = |text: &str| game.session.read_copied(text).err();

    for other in ["", "hello", "https://example.com/[a]", &text[30..]] {
        assert_eq!(problem(other), Some(CopiedStationError::NotAStation));
    }
    for damaged in [&text[..text.len() / 2], "[Idle Spacestation ]"] {
        assert_eq!(problem(damaged), Some(CopiedStationError::Damaged));
    }
    // One letter changed, wherever it is, never makes another station. A few bits mean nothing.
    let whole = game.session.read_copied(&text);
    for at in "[Idle Spacestation ".len()..text.len() - 1 {
        let other = if text.as_bytes()[at] == b'A' {
            "B"
        } else {
            "A"
        };
        let mut changed = text.clone();
        changed.replace_range(at..=at, other);
        let read = game.session.read_copied(&changed);
        assert!(
            read == Err(CopiedStationError::Damaged) || read == whole,
            "{changed}"
        );
    }
}

#[test]
fn a_good_copy_pasted_after_a_bad_one_is_read() {
    let phone = game_making_materials(&Computer::new(), "Second Try");
    let text = phone.session.copy_station();
    let game = Computer::new().open_game();

    for before in [&text[..100], "My [Idle Spacestation save]: ", NEWER] {
        let copied = game.session.read_copied(&format!("{before}{text}"));
        assert_eq!(copied.expect(before).view().name, "Second Try");
    }
}

#[test]
fn a_copied_station_is_saved_once_saving_works_again() {
    let text = game_making_materials(&Computer::new(), "From the Phone")
        .session
        .copy_station();
    let computer = Computer::new();
    let game = computer.open_game();
    computer.set_trouble(Trouble::CannotWrite);

    paste(&text, &game);
    assert_eq!(game.name(), "From the Phone");
    assert!(game.session.notice().is_some());

    computer.set_trouble(Trouble::None);
    game.save();
    assert_eq!(game.session.notice(), None);
    assert_eq!(computer.open_game().name(), "From the Phone");
}

#[test]
fn a_copied_station_leaves_a_save_that_is_not_this_games_alone_and_says_so() {
    let text = game_making_materials(&Computer::new(), "From the Phone")
        .session
        .copy_station();

    let taken_over = Computer::new();
    let older = taken_over.open_game();
    let newer = taken_over.open_game();
    newer.rename("Kept");
    newer.save();
    paste(&text, &older);
    assert!(older.session.notice().is_some());
    assert_eq!(taken_over.open_game().name(), "Kept");

    let out_of_reach = Computer::new();
    out_of_reach.open_game().rename("Unsaved");
    let saved = out_of_reach.saved();
    out_of_reach.set_trouble(Trouble::CannotRead);
    let game = out_of_reach.open_game();
    game.session.dismiss_notice();
    paste(&text, &game);
    assert!(game.session.notice().is_some());
    assert_eq!(out_of_reach.saved(), saved);
}

/// Written by the first version that could copy a station. Later ones have to read it as it is.
const FIRST_COPIED: &str = "\
    [Idle Spacestation eNp1UMFqwzAM/ZWhcyjpWNnIcYUe1+MOYxjPURNRxwqynQ5C/n1K1o4FNp8s8d7Te2+EA\
    SUSB6h2BUQ7YG1sgmqEiC5CtX0qr6+AYAPrqpwUmGxaSKNuO4QKDiQx3e25J6yhAEHrEssM8DigV6UCOKc+q/jD5\
    lE1WrS14xx0ca/i+JmMFaHBekPhl4Pd6nJnEwpZr+Nuo6YiykAO40w42A8h9+PsGDwFXFtwgpfl0/MFxXjqSO9vy\
    3KaVNzmxN2VDy+cjqcTypLHcYhJsrtpawENRnOiQLFVRKVWLizn+Ruy9wV4m4NrvyeVlrzwvI1pxtzSlX+HM52t1\
    Xm5mbc9hppCYxJ1+B8ztiyLJQXo6LmB6k0ruAaoVt0o4KDF1/u5jAJe+YxQjPAsnJs23WpbU96n6Qv8A7qb]";

/// The same, but its save says that it is version 9999.
const NEWER: &str = "\
    [Idle Spacestation eNqrVipLLSrOzM9TslKwBAIdBaXixLLUlPjEEqBItVJxanIxkGFoYQAFQAV5iXn5IEGDW\
    pDqksQSoHYQP1rJMSM1MUUpthYATDwZRg]";

#[test]
fn a_station_copied_by_the_first_version_that_could_is_still_read() {
    let game = Computer::new().open_game();

    let copied = game.session.read_copied(FIRST_COPIED).unwrap();

    assert_eq!(copied.view().name, "First Copied");
    assert!(copied.view().service(Service::Fabrication).is_some());
}

#[test]
fn a_station_copied_by_a_newer_version_asks_for_an_update() {
    let game = Computer::new().open_game();

    let problem = game.session.read_copied(NEWER).err();

    assert_eq!(problem, Some(CopiedStationError::Newer));
}
