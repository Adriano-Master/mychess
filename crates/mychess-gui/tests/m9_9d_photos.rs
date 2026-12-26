//! M9-9d (GUI, spec `docs/specs/m9-9-bandeiras-e-fotos.md`): the photos of
//! players outside the information window — the player strip (F1), the
//! tournament table (F2) and the player report (F3) — plus the preference
//! that turns them on (F4) and the bounds of the cache (section 3.4).
//!
//! `iced_test` selectors cannot see an image widget, so what is drawn is
//! checked on the pixels (`render_common`), as the M6-3e tests do: the
//! photos of these tests are plain red, and nothing else in the interface is
//! that exact red.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

mod m6_3c_common;
mod render_common;

use iced::Size;
use m6_3c_common::*;
use mychess_app::crosstable::CrosstableMessage;
use mychess_app::{PaneKind, PlayersPrefs, PrefChange, PrefsMessage};
use mychess_gui::windows::crosstable_panel::slot_height;
use mychess_gui::windows::player_report::PrUiMessage;
use render_common::{SCALE, Shot, render};

/// The red of the photos of these tests.
const RED_PIXEL: [u8; 4] = [255, 0, 0, 255];

/// Big enough for the board panel to get the **full** strips, the only ones
/// that have an avatar slot (`FULL_MIN_BOARD`, spec M2-5).
const WINDOW: Size = Size::new(1600.0, 1000.0);

/// The render tests draw one at a time (shared font system and renderer).
fn render_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A red PNG of `width` x `height` pixels.
fn red_png(width: u32, height: u32) -> Vec<u8> {
    let picture = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        width,
        height,
        image::Rgba([255, 0, 0, 255]),
    ));
    let mut out = std::io::Cursor::new(Vec::new());
    picture
        .write_to(&mut out, image::ImageFormat::Png)
        .expect("encode");
    out.into_inner()
}

/// How many red device pixels the window has.
fn red_pixels(shot: &Shot) -> usize {
    let height = (WINDOW.height * SCALE) as u32;
    let mut count = 0;
    for y in 0..height {
        for x in 0..shot.width {
            if shot.pixel(x, y) == RED_PIXEL {
                count += 1;
            }
        }
    }
    count
}

fn drawn(tools: &Tools) -> usize {
    red_pixels(&render(tools.shell().view(), WINDOW))
}

/// The preferences of the strips with the photos on or off (F4).
fn players_prefs(tools: &Tools, show_photos: bool) -> PlayersPrefs {
    PlayersPrefs {
        show_photos,
        ..tools.app().prefs.players
    }
}

fn set_photos(tools: &mut Tools, on: bool) {
    let prefs = players_prefs(tools, on);
    tools
        .rig
        .app_msg(mychess_app::Message::Prefs(PrefsMessage::Set(
            PrefChange::Players(prefs),
        )));
}

/// A rig with the six games, the spelling file, a photo file per entry of
/// `photos` and the photos **off** (the default of the preference).
fn rig(photos: &[(&str, Vec<u8>)]) -> Tools {
    let mut tools = Tools::new();
    let dir = tools.dir.path().join("data").join("photos");
    std::fs::create_dir_all(&dir).expect("photos dir");
    for (name, bytes) in photos {
        std::fs::write(dir.join(format!("{name}.png")), bytes).expect("photo");
    }
    tools.open_base(&six());
    tools.load_ssp();
    assert!(
        !tools.app().show_player_photos(),
        "the preference starts off, as the Scid's gameInfo(photos)"
    );
    tools
}

/// Loads the game `number` of the base (its players fill the strips).
fn load_game(tools: &mut Tools, number: u32) {
    let slot = tools.app().bases.current();
    tools.rig.app_msg(BasesMessage::LoadGame { slot, number });
}

// ------------------------------------------------------- F1: the strips

#[test]
fn the_strip_draws_the_photo_in_place_of_the_avatar_only_with_the_preference_on() {
    let _guard = render_lock();
    // Game 1 is Alfa (White) against Beta: only Alfa has a photo.
    let mut tools = rig(&[("Alfa, A", red_png(8, 8))]);
    load_game(&mut tools, 1);
    assert_eq!(drawn(&tools), 0, "nothing red while the preference is off");
    set_photos(&mut tools, true);
    let with_photo = drawn(&tools);
    assert!(with_photo > 0, "the photo of the strip is drawn");
    // 40x40 logical pixels, cropped square (F1), in device pixels.
    let box_px = (40.0 * SCALE) as usize * (40.0 * SCALE) as usize;
    assert!(
        with_photo <= box_px,
        "the photo stays inside the avatar box: {with_photo} of {box_px}"
    );
    set_photos(&mut tools, false);
    assert_eq!(drawn(&tools), 0, "turning it off takes the photo away");
}

#[test]
fn a_wide_photo_is_fitted_in_the_slot_and_never_drawn_outside_it() {
    let _guard = render_lock();
    // A 4:1 picture keeps its proportions inside the 40x40 box (D4804: it is
    // fitted, not cropped), so it draws 40x10 logical pixels and nothing
    // over the name beside it.
    let mut tools = rig(&[("Alfa, A", red_png(32, 8))]);
    load_game(&mut tools, 1);
    set_photos(&mut tools, true);
    let expected = (40.0 * SCALE) as usize * (10.0 * SCALE) as usize;
    let drawn = drawn(&tools);
    assert!(
        drawn.abs_diff(expected) <= 4 * (40.0 * SCALE) as usize,
        "fitted 40x10: {drawn} red pixels, about {expected} expected"
    );
}

#[test]
fn the_strip_keeps_the_avatar_until_the_decoding_answers() {
    let _guard = render_lock();
    let mut tools = rig(&[("Alfa, A", red_png(8, 8))]);
    load_game(&mut tools, 1);
    // The preference goes on without running what the shell starts: the name
    // is not resolved and nothing is decoded yet.
    let prefs = players_prefs(&tools, true);
    let task = tools
        .rig
        .rig
        .shell
        .update(Message::App(mychess_app::Message::Prefs(
            PrefsMessage::Set(PrefChange::Players(prefs)),
        )));
    assert_eq!(drawn(&tools), 0, "the generic avatar, never a gap");
    tools.rig.drain(task);
    assert!(drawn(&tools) > 0, "the photo arrives with the answer");
}

#[test]
fn a_player_without_a_photo_keeps_the_avatar_and_asks_only_once() {
    let mut tools = rig(&[("Gama, G", red_png(8, 8))]);
    // Game 1 is Alfa against Beta: neither has a photo.
    load_game(&mut tools, 1);
    set_photos(&mut tools, true);
    assert_eq!(drawn(&tools), 0, "no photo to draw");
    // The two names were resolved (to "no photo"), so nothing is started
    // again on the updates that follow.
    let idle = tools
        .rig
        .rig
        .shell
        .update(Message::Ui(UiMessage::ShowAbout(false)))
        .units();
    assert_eq!(idle, 0, "no name is looked up twice");
}

// --------------------------------------------- F2: the tournament table

/// Opens the crosstable panel and waits for the table.
fn open_crosstable(tools: &mut Tools) {
    tools.rig.ui(UiMessage::TogglePane(PaneKind::Crosstable));
    tools.rig.app_msg(CrosstableMessage::Open);
    assert!(
        tools.app().crosstable_table_view().is_some(),
        "the table of the tournament of the game on screen"
    );
}

#[test]
fn the_table_draws_the_thumbnail_of_a_player_who_is_not_in_the_strips() {
    let _guard = render_lock();
    // Gama plays in the tournament of game 1 (Alfa, Beta, Gama) but not in
    // that game: a red pixel can only come from the table.
    let mut tools = rig(&[("Gama, G", red_png(8, 8))]);
    load_game(&mut tools, 1);
    set_photos(&mut tools, true);
    assert_eq!(drawn(&tools), 0, "the panel is closed");
    open_crosstable(&mut tools);
    assert!(drawn(&tools) > 0, "the thumbnail of the row of Gama");
    set_photos(&mut tools, false);
    assert_eq!(drawn(&tools), 0, "and it goes away with the preference");
}

#[test]
fn the_rows_of_the_table_make_room_for_the_thumbnail() {
    let mut tools = rig(&[("Gama, G", red_png(8, 8))]);
    load_game(&mut tools, 1);
    open_crosstable(&mut tools);
    let heights = |tools: &Tools| {
        tools
            .shell()
            .ui
            .dialogs
            .panels
            .cross_layout
            .as_ref()
            .expect("the layout of the table")
            .heights()
            .to_vec()
    };
    let without = heights(&tools);
    assert_eq!(without[0], slot_height(false, false));
    set_photos(&mut tools, true);
    let with = heights(&tools);
    assert_eq!(with[0], slot_height(false, true));
    assert!(with[0] > without[0], "{:?} vs {:?}", with[0], without[0]);
}

#[test]
fn with_the_preference_off_the_table_decodes_nothing() {
    let mut tools = rig(&[
        ("Alfa, A", red_png(8, 8)),
        ("Beta, B", red_png(6, 6)),
        ("Gama, G", red_png(4, 4)),
    ]);
    load_game(&mut tools, 1);
    open_crosstable(&mut tools);
    let idle = tools
        .rig
        .rig
        .shell
        .update(Message::Ui(UiMessage::ShowAbout(false)))
        .units();
    assert_eq!(idle, 0, "no photo is looked up nor decoded");
}

// ------------------------------------------------- F3: the player report

#[test]
fn the_report_draws_the_photo_of_its_player_in_the_header() {
    let _guard = render_lock();
    let mut tools = rig(&[("Gama, G", red_png(8, 8))]);
    load_game(&mut tools, 2);
    set_photos(&mut tools, true);
    let before = drawn(&tools);
    tools
        .rig
        .msg(Message::PlayerReportUi(PrUiMessage::Open(Some(
            "Gama, G".to_owned(),
        ))));
    tools
        .rig
        .msg(Message::PlayerReportUi(PrUiMessage::Generate));
    assert!(
        tools.app().player_report_view().report.is_some(),
        "the report was generated"
    );
    let after = drawn(&tools);
    assert!(
        after > before,
        "the photo of the header: {before} before, {after} after"
    );
}
