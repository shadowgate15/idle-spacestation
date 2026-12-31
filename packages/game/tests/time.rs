//! What happens as time passes.

mod common;

use std::time::Duration;

use game::Service;

use common::{assign, new_station, operation, with_fabrication_online};

const FABRICATION: Service = Service::Fabrication;
const MINUTE: Duration = Duration::from_secs(60);

#[test]
fn staffed_fabrication_adds_to_the_stockpile_at_the_rate_shown() {
    let mut station = with_fabrication_online();
    assign(&mut station, FABRICATION, 10).unwrap();
    let before = station.view().materials;

    station.advance(MINUTE);

    let made = station.view().materials.stock - before.stock;
    assert!(made > 0.0);
    assert!((made - before.rate * 60.0).abs() < 1e-6);
}

#[test]
fn the_same_total_time_gives_the_same_result_however_it_is_divided() {
    let mut whole = with_fabrication_online();
    assign(&mut whole, FABRICATION, 10).unwrap();
    // Lengths that no step size divides evenly, from a frame to a slowed background timer.
    let pieces =
        [16_683_333, 1, 250_000_007, 999_999_999, 61_300_000_011].map(Duration::from_nanos);
    let mut divided = whole.clone();
    let mut total = Duration::ZERO;
    for piece in pieces.into_iter().cycle().take(200) {
        divided.advance(piece);
        total += piece;
    }

    whole.advance(total);

    assert_eq!(divided.view(), whole.view());
}

#[test]
fn materials_are_made_in_proportion_to_efficiency() {
    let made_in_a_minute = |crew| {
        let mut station = with_fabrication_online();
        assign(&mut station, FABRICATION, crew).unwrap();
        let before = station.view().materials.stock;
        station.advance(MINUTE);
        let made = station.view().materials.stock - before;
        (operation(&station, FABRICATION).efficiency, made)
    };

    let (partial_efficiency, partly_staffed) = made_in_a_minute(1);
    let (full_efficiency, fully_staffed) = made_in_a_minute(10);

    assert!(partial_efficiency < full_efficiency);
    let expected = partial_efficiency / full_efficiency;
    assert!((partly_staffed / fully_staffed - expected).abs() < 1e-6);
}

#[test]
fn nothing_is_made_until_fabrication_is_online_and_staffed() {
    for mut station in [new_station(), with_fabrication_online()] {
        let before = station.view().materials.stock;

        station.advance(MINUTE);

        assert_eq!(station.view().materials.stock, before);
    }
}

#[test]
fn the_calendar_counts_time_that_the_timer_missed_while_asleep() {
    let second = Duration::from_secs(1);
    for (timer, calendar, passed) in [
        (second, second, second),
        // Asleep, whether or not the timer went on.
        (second, 600 * MINUTE, 600 * MINUTE),
        (600 * MINUTE, 600 * MINUTE, 600 * MINUTE),
        // The clock was put back, so by the calendar no time passed.
        (second, Duration::ZERO, second),
        // The two never agree exactly, and the timer is the steadier.
        (second, Duration::from_millis(1_003), second),
    ] {
        assert_eq!(game::time_passed(timer, calendar), passed, "{calendar:?}");
    }
}
