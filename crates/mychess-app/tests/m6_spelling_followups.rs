//! The two follow-ups of M6: the spelling file feeds the title, country and
//! age columns of the crosstable (D3365) and the progress of its reading is
//! exposed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::assert_is_empty)]
mod m6_4_common;

use m6_4_common::*;
use mychess_app::SpellingMessage;
use mychess_app::crosstable::{CrossFlag, CrosstableBody};

const GAMES3: [Spec; 3] = [
    (
        "Club",
        "Rio",
        "2020.05.01",
        "1",
        "Alfa, A",
        "Beta, B",
        "1-0",
        2400,
        2300,
        "1. e4 e5 2. Qh5 Nc6 3. Qxf7# 1-0",
    ),
    (
        "Club",
        "Rio",
        "2020.05.01",
        "2",
        "Alfa, A",
        "Gama, G",
        "1/2-1/2",
        2410,
        2200,
        "1. d4 d5 2. c4 e6 1/2-1/2",
    ),
    (
        "Club",
        "Rio",
        "2020.05.01",
        "3",
        "Beta, B",
        "Gama, G",
        "1-0",
        2300,
        2200,
        "1. Nf3 d5 2. Ng1 Nf6 1-0",
    ),
];

const SSP: &str = "@PLAYER \"., -_*\"\n\
Alfa, A #GM BRA [2520] 1980.01.01\n\
Gama, G #- BRA [2050] 1970.??.??\n\
@EVENT \",. -_\"\n\
@SITE \"., -_()\"\n\
@ROUND \"\"\n";

fn first_row(rig: &Rig) -> (String, String, Option<u32>) {
    let CrosstableBody::Table(t) = rig.state.crosstable_view().body else {
        panic!("no table");
    };
    let r = t.rows.iter().find(|r| r.name == "Alfa, A").expect("row");
    (r.title.clone(), r.country.clone(), r.age)
}

#[test]
fn loading_and_unloading_the_spelling_file_recomputes_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let mut rig = Rig::new();
    let slot = rig.open_games(dir.path(), "s.pgn", &GAMES3);
    rig.load(slot, 1);
    rig.send(CrosstableMessage::SetFlag(CrossFlag::Titles, true));
    rig.send(CrosstableMessage::SetFlag(CrossFlag::Countries, true));
    rig.send(CrosstableMessage::SetFlag(CrossFlag::Ages, true));
    rig.send(CrosstableMessage::Open);
    assert!(!rig.state.crosstable_view().bio_available);
    assert_eq!(first_row(&rig), (String::new(), String::new(), None));

    let path = dir.path().join("spelling.ssp");
    std::fs::write(&path, SSP).unwrap();
    rig.send(SpellingMessage::Load(path));
    rig.fire_delays();
    assert!(rig.state.crosstable_view().bio_available);
    let (title, country, age) = first_row(&rig);
    assert_eq!((title.as_str(), country.as_str()), ("gm", "BRA"));
    assert!(age.is_some());

    rig.send(SpellingMessage::Unload);
    rig.fire_delays();
    assert!(!rig.state.crosstable_view().bio_available);
    assert_eq!(first_row(&rig), (String::new(), String::new(), None));
}

#[test]
fn the_progress_is_exposed_for_a_load_asked_for_and_not_for_the_idle_state() {
    let mut rig = Rig::new();
    assert_eq!(rig.state.spelling_load_progress(), None);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spelling.ssp");
    std::fs::write(&path, SSP).unwrap();
    // Not performed: the load stays in flight.
    let effects = rig.raw(SpellingMessage::Load(path));
    assert!(!effects.is_empty());
    assert!(rig.state.spelling_load_progress().is_some());
}
