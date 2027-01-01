//! Time that passes while the player isn't there, and time that doesn't.

mod common;

use std::{thread, time::Duration};

use game::{Action, Event, Part, Service, Station};
use session::{Clock, SystemClock};

use common::{Computer, Copy};

const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);

/// Opens a game in which fabrication is making Materials.
fn open_working_game(computer: &Computer) -> Copy {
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
    game.save();
    game
}

fn stock(game: &Copy) -> f64 {
    game.session.view().materials.stock
}

/// What the game would make in this time, while the player watches.
fn made_in(game: &Copy, time: Duration) -> f64 {
    game.session.view().materials.rate * time.as_secs_f64()
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6 * expected.max(1.0),
        "{actual} isn't {expected}"
    );
}

#[test]
fn the_station_works_on_while_the_game_is_closed() {
    let computer = Computer::new();
    let left = open_working_game(&computer);
    let (before, made) = (stock(&left), made_in(&left, HOUR));
    drop(left);

    computer.wait(HOUR);
    let resumed = computer.open_game();

    let absence = resumed.session.absence().unwrap();
    assert_eq!(absence.lasted, HOUR);
    assert_close(absence.materials_made, made);
    assert_close(stock(&resumed), before + made);
    // It is counted once.
    resumed.session.catch_up();
    assert_close(stock(&resumed), before + made);
}

#[test]
fn the_station_works_on_while_the_computer_is_asleep() {
    let computer = Computer::new();
    let game = open_working_game(&computer);
    let (before, made) = (stock(&game), made_in(&game, HOUR));

    computer.sleep(HOUR);
    game.session.catch_up();

    let absence = game.session.absence().unwrap();
    assert_eq!(absence.lasted, HOUR);
    assert_close(absence.materials_made, made);
    assert_close(stock(&game), before + made);
}

#[test]
fn time_asleep_is_told_even_if_a_save_notices_it_first() {
    let computer = Computer::new();
    let game = open_working_game(&computer);

    computer.sleep(HOUR);
    game.save_from_another_thread();
    game.session.catch_up();

    assert_eq!(game.session.absence().unwrap().lasted, HOUR);
}

#[test]
fn time_spent_playing_is_no_absence() {
    let computer = Computer::new();
    let game = open_working_game(&computer);
    let (before, made) = (stock(&game), made_in(&game, HOUR));

    for _ in 0..60 {
        computer.wait(MINUTE);
        game.session.catch_up();
    }

    assert_eq!(game.session.absence(), None);
    assert_close(stock(&game), before + made);
}

#[test]
fn a_calendar_put_back_while_the_game_is_closed_counts_as_no_time_away() {
    let computer = Computer::new();
    let left = open_working_game(&computer);
    let before = left.session.view();
    drop(left);

    computer.wait(HOUR);
    computer.put_calendar_back(2 * HOUR);
    let resumed = computer.open_game();

    assert_eq!(resumed.session.view(), before);
    assert_eq!(resumed.session.absence(), None);
    // From here on, time counts as it always does.
    let made = made_in(&resumed, MINUTE);
    computer.wait(MINUTE);
    resumed.session.catch_up();
    assert_close(stock(&resumed), before.materials.stock + made);
}

#[test]
fn a_calendar_put_back_while_the_game_runs_loses_no_time() {
    let computer = Computer::new();
    let game = open_working_game(&computer);
    let (before, made) = (stock(&game), made_in(&game, 2 * MINUTE));

    computer.wait(MINUTE);
    computer.put_calendar_back(24 * HOUR);
    game.session.catch_up();
    computer.wait(MINUTE);
    game.save();

    assert_close(stock(&game), before + made);
    assert_eq!(game.session.absence(), None);
    drop(game);
    // The save goes by the new calendar, so time away is right again.
    computer.wait(HOUR);
    let absence = computer.open_game().session.absence().unwrap();
    assert_eq!(absence.lasted, HOUR);
}

#[test]
fn two_absences_the_player_has_not_seen_are_told_as_one() {
    let computer = Computer::new();
    let left = open_working_game(&computer);
    let made = made_in(&left, 3 * HOUR);
    drop(left);

    computer.wait(HOUR);
    let resumed = computer.open_game();
    computer.sleep(2 * HOUR);
    resumed.session.catch_up();

    let absence = resumed.session.absence().unwrap();
    assert_eq!(absence.lasted, 3 * HOUR);
    assert_close(absence.materials_made, made);
}

#[test]
fn an_absence_the_player_has_seen_is_not_told_again() {
    let computer = Computer::new();
    let game = computer.open_game();
    computer.sleep(HOUR);
    game.session.catch_up();

    game.session.dismiss_absence();
    assert_eq!(game.session.absence(), None);

    computer.sleep(2 * HOUR);
    game.session.catch_up();
    assert_eq!(game.session.absence().unwrap().lasted, 2 * HOUR);
}

#[test]
fn time_before_starting_over_does_not_go_to_the_new_station() {
    let computer = Computer::new();
    let game = open_working_game(&computer);
    computer.sleep(HOUR);
    game.session.catch_up();
    computer.sleep(HOUR);

    game.session.start_over();
    game.session.catch_up();

    assert_eq!(game.session.absence(), None);
    let mut untouched = Station::new(game.name());
    assert_eq!(game.session.view(), untouched.view());
    // It does live through the time from then on.
    computer.sleep(HOUR);
    game.session.catch_up();
    untouched.advance(HOUR);
    assert_eq!(game.session.view(), untouched.view());
    assert_eq!(game.session.absence().unwrap().lasted, HOUR);
}

/// Opens a game in which the station is about to notice that it is short of something.
fn open_game_heading_for_a_shortage(computer: &Computer) -> Copy {
    let game = open_working_game(computer);
    computer.sleep(24 * HOUR);
    game.session.catch_up();
    game.session.dismiss_absence();
    let upgrade = Action::Upgrade {
        part: Part::Service(Service::Fabrication),
    };
    while game.session.apply(upgrade).is_ok() {}
    game.save();
    game.session.take_events();
    game
}

fn is_shortage(event: &Event) -> bool {
    matches!(event, Event::ShortageStarted(_))
}

#[test]
fn what_happens_during_an_absence_is_not_reported_as_it_would_be_while_playing() {
    let playing = Computer::new();
    let game = open_game_heading_for_a_shortage(&playing);
    playing.wait(MINUTE);
    game.session.catch_up();
    assert!(game.session.take_events().iter().any(is_shortage));

    let asleep = Computer::new();
    let game = open_game_heading_for_a_shortage(&asleep);
    let log = game.session.view().log;
    asleep.sleep(HOUR);
    game.session.catch_up();
    assert_ne!(game.session.view().log, log);
    assert_eq!(game.session.take_events(), []);

    let closed = Computer::new();
    drop(open_game_heading_for_a_shortage(&closed));
    closed.wait(HOUR);
    let game = closed.open_game();
    assert_ne!(game.session.view().log, log);
    assert_eq!(game.session.take_events(), []);
}

#[test]
fn how_long_the_game_has_been_open_includes_time_asleep_and_never_goes_back() {
    let computer = Computer::new();
    drop(computer.open_game());
    computer.wait(HOUR);
    let game = computer.open_game();
    assert_eq!(game.session.open_for(), Duration::ZERO);

    computer.wait(MINUTE);
    // It doesn't wait for the station to catch up.
    assert_eq!(game.session.open_for(), MINUTE);
    game.session.catch_up();
    computer.sleep(HOUR);
    game.save();
    computer.put_calendar_back(24 * HOUR);
    game.session.start_over();
    computer.wait(MINUTE);

    assert_eq!(game.session.open_for(), HOUR + 2 * MINUTE);
}

#[test]
fn the_computers_own_clock_goes_on() {
    let clock = SystemClock::start();
    let before = clock.now();

    thread::sleep(Duration::from_millis(20));

    let after = clock.now();
    assert!(after.timer - before.timer >= Duration::from_millis(20));
    // Long after 1970.
    assert!(after.calendar > 1_700_000_000 * SECOND);
}
