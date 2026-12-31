//! What the station does while the player is away, and what it tells them afterwards.

mod common;

use std::time::Duration;

use game::{Action, Part, Service, Station};

use common::{
    assert_close, assign, at_its_best_after, best_next, bring_online, building, crew_needed, grow,
    in_a_shortage, limit_power, new_station, remove, settle, staff, upgrade, with_cooling_online,
    with_everything_online, with_fabrication_half_staffed, with_fabrication_online,
    with_life_support_online, with_materials, with_stage_started, SERVICES,
};

const MINUTE: Duration = Duration::from_secs(60);
const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// Stations in every kind of condition, from one where nothing is online to one still growing.
fn stations() -> Vec<Station> {
    let mut well_played = with_everything_online();
    for _ in 0..20 {
        let next = best_next(&well_played);
        grow(&mut well_played, next);
    }
    let mut automated = with_materials(&well_played, 1e6);
    automated.apply(Action::BuyAutomation).unwrap();
    // Room for more crew, some of whom are needed to make more room.
    upgrade(&mut automated, Part::Service(Service::LifeSupport)).unwrap();
    upgrade(&mut automated, Part::Service(Service::Fabrication)).unwrap();
    let mut limited = well_played.clone();
    limit_power(&mut limited, Service::Cooling, 30).unwrap();
    limit_power(&mut limited, Service::LifeSupport, 70).unwrap();
    let mut short_of_power =
        at_its_best_after(&well_played, &[Part::Service(Service::Fabrication); 12]);
    staff(
        &mut short_of_power,
        &SERVICES.map(|service| (service, crew_needed(&well_played, service))),
    );
    // Fabrication is short of crew until a stage is finished, and then gets those who worked on it.
    // An empty stockpile shows whether that comes a moment too soon or too late.
    let mut building_slowly = with_stage_started();
    while building_slowly.view().crew.unassigned > 1 {
        let [fabrication, cooling] = [Service::Fabrication, Service::Cooling].map(Part::Service);
        building_slowly =
            at_its_best_after(&building_slowly, &[fabrication, cooling, Part::Reactor]);
    }
    let half = crew_needed(&building_slowly, Service::Construction) / 2 + 1;
    remove(&mut building_slowly, Service::Fabrication, half).unwrap();
    assign(&mut building_slowly, Service::Construction, half).unwrap();
    let automated_again = Action::SwitchAutomation { is_on: true };
    building_slowly.apply(automated_again).unwrap();
    let building_slowly = with_materials(&building_slowly, 0.0);
    let mut built = building_slowly.clone();
    built.advance(8 * HOUR);
    assert!(built.view().crew.unassigned <= 1);
    assert!(built.view().materials.rate > building_slowly.view().materials.rate);
    vec![
        new_station(),
        with_fabrication_online(),
        with_fabrication_half_staffed(),
        with_cooling_online(),
        with_life_support_online(),
        in_a_shortage(),
        well_played,
        automated,
        limited,
        short_of_power,
        building(),
        building_slowly,
    ]
}

/// Runs the station in stretches as short as those of play.
fn play(station: &mut Station, time: Duration) {
    for _ in 0..time.as_secs() / 10 {
        station.advance(Duration::from_secs(10));
    }
}

#[test]
fn an_absence_leaves_the_station_as_playing_for_as_long_would() {
    for station in stations() {
        let mut left = station.clone();
        let mut played = station;

        left.advance_through_absence(8 * HOUR);
        play(&mut played, 8 * HOUR);

        let (mut left, mut played) = (left.view(), played.view());
        assert_close(left.materials.stock, played.materials.stock);
        // Rounding may differ in the last digits, which show in what an upgrade still lacks too.
        left.materials.stock = 0.0;
        played.materials.stock = 0.0;
        assert_eq!(left.headline, played.headline);
        assert_eq!(left.log, played.log);
        assert_eq!(left.crew, played.crew);
        assert_eq!(left.power, played.power);
        assert_eq!(left.balance, played.balance);
        assert_eq!(left.construction, played.construction);
        assert_eq!(left.materials, played.materials);
    }
}

/// A clock that was set wrong can make an absence last for decades. Running each step of one would
/// keep the player waiting for minutes, or for hours in a build for development.
#[test]
fn even_the_longest_absence_is_over_at_once() {
    let started = std::time::Instant::now();
    for mut station in stations() {
        station.advance_through_absence(100 * 365 * DAY);

        assert!(station.view().materials.stock.is_finite());
        assert!(Station::load(&station.save()).is_ok());
    }
    assert!(started.elapsed() < Duration::from_secs(30));
}

#[test]
fn an_absence_reports_the_materials_made_and_the_crew_who_arrived() {
    let mut station = with_life_support_online();
    staff(
        &mut station,
        &[(Service::LifeSupport, 1), (Service::Fabrication, 1)],
    );
    let before = station.view();
    assert!(before.crew.next_arrival.is_some());

    let absence = station.advance_through_absence(8 * HOUR).unwrap();

    let after = station.view();
    assert_eq!(absence.lasted, 8 * HOUR);
    assert!(absence.materials_made > 0.0);
    assert_close(
        absence.materials_made,
        after.materials.stock - before.materials.stock,
    );
    assert!(absence.crew_arrived > 0);
    assert_eq!(
        absence.crew_arrived,
        after.crew.headcount - before.crew.headcount
    );
}

#[test]
fn an_absence_too_short_to_mention_still_counts() {
    let mut station = with_fabrication_half_staffed();
    let before = station.view().materials;

    let absence = station.advance_through_absence(5 * MINUTE - Duration::from_secs(1));

    assert_eq!(absence, None);
    assert_close(
        station.view().materials.stock,
        before.stock + before.rate * 299.0,
    );
    assert!(station.advance_through_absence(5 * MINUTE).is_some());
}

#[test]
fn absences_the_player_has_not_seen_yet_are_reported_as_one() {
    let mut station = with_everything_online();
    let first = station.advance_through_absence(HOUR).unwrap();
    let second = station.advance_through_absence(2 * HOUR).unwrap();
    let made = first.materials_made + second.materials_made;

    let both = first.and(second);

    assert_eq!(both.lasted, 3 * HOUR);
    assert_close(both.materials_made, made);
}

#[test]
fn the_station_does_not_claim_to_have_worked_when_it_made_nothing() {
    let mut idle = with_fabrication_online();
    let mut busy = with_everything_online();
    let idle = idle.advance_through_absence(HOUR).unwrap();
    let busy = busy.advance_through_absence(HOUR).unwrap();

    assert_eq!(idle.materials_made, 0.0);
    assert_ne!(idle.remark(), busy.remark());
}

#[test]
fn a_save_remembers_when_it_was_written() {
    let mut station = new_station();
    bring_online(&mut station, Service::Fabrication).unwrap();
    settle(&mut station);
    let now = Duration::from_millis(1_798_725_151_250);

    let text = station.save_at(now);

    assert_eq!(game::saved_at(&text), Some(now));
    assert_eq!(Station::load(&text).unwrap().view(), station.view());
}

#[test]
fn a_save_from_before_absences_counted_does_not_say_when_it_was_written() {
    let text = include_str!("saves/before_retune/fabrication_ahead.json");

    assert_eq!(game::saved_at(text), None);
    assert!(Station::load(text).is_ok());
    assert_eq!(game::saved_at("not a save"), None);
}
