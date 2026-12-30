//! What the station is called.

mod common;

use game::{suggested_name, Action, Refusal, Station};

use common::new_station;

fn rename(station: &mut Station, name: &str) -> Result<(), Refusal> {
    station.apply(Action::Rename { name })
}

#[test]
fn a_new_name_is_shown_and_saved() {
    let mut station = new_station();

    rename(&mut station, "Adequate Shielding").unwrap();

    assert_eq!(station.view().name, "Adequate Shielding");
    let resumed = Station::load(&station.save()).unwrap();
    assert_eq!(resumed.view().name, "Adequate Shielding");
}

#[test]
fn space_around_a_new_name_is_ignored() {
    let mut station = new_station();

    rename(&mut station, "  Adequate Shielding\n").unwrap();

    assert_eq!(station.view().name, "Adequate Shielding");
}

#[test]
fn a_blank_name_is_refused_and_changes_nothing() {
    let mut station = new_station();

    for blank in ["", "   "] {
        assert_eq!(rename(&mut station, blank), Err(Refusal::NameBlank));
    }

    assert_eq!(station.view().name, "Long Patience");
}

#[test]
fn a_name_too_long_to_show_is_refused_and_changes_nothing() {
    let mut station = new_station();

    assert_eq!(
        rename(&mut station, &"é".repeat(1000)),
        Err(Refusal::NameTooLong)
    );

    assert_eq!(station.view().name, "Long Patience");
}

#[test]
fn different_choices_suggest_different_names() {
    assert_ne!(suggested_name(0), suggested_name(1));
}

#[test]
fn any_choice_suggests_a_name_the_player_could_have_given() {
    let mut station = new_station();

    for choice in (0..1000).chain([u64::MAX]) {
        let name = suggested_name(choice);

        rename(&mut station, name).unwrap();

        assert_eq!(station.view().name, name);
    }
}
