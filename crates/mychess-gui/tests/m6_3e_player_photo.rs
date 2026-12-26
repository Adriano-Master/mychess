//! M6-3e (GUI): the photo of the player information window (spec
//! `docs/specs/m6-3-jogadores-torneios-spelling.md`, section "M6-3e",
//! D4770-D4779).
//!
//! `iced_test` selectors cannot see an image widget (they know containers,
//! text, scrollables and inputs), so the drawing is checked on the pixels
//! (`render_common`) and the rest through the shell: the cache state after
//! `update`, the answer of the decoding task and the number of tasks an
//! update starts.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::format_push_string
)]

mod m6_3c_common;
mod render_common;

use std::io::Cursor;
use std::path::Path;
use std::sync::Arc;

use iced::{Size, Task};
use iced_test::futures::futures::StreamExt;
use iced_test::runtime::{Action, task::into_stream};
use iced_test::selector::Candidate;
use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use m6_3c_common::*;
use mychess_app::PlayerInfoMessage;
use render_common::{SCALE, Shot, render};

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const RED_PIXEL: [u8; 4] = [255, 0, 0, 255];

/// The render tests draw one at a time (shared font system and renderer).
fn render_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbaImage::from_pixel(width, height, RED)
        .write_to(&mut out, ImageFormat::Png)
        .expect("png");
    out.into_inner()
}

fn jpeg(width: u32, height: u32) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbImage::from_pixel(width, height, Rgb([255, 0, 0]))
        .write_to(&mut out, ImageFormat::Jpeg)
        .expect("jpeg");
    out.into_inner()
}

fn gif(width: u32, height: u32) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    RgbaImage::from_pixel(width, height, RED)
        .write_to(&mut out, ImageFormat::Gif)
        .expect("gif");
    out.into_inner()
}

/// The 1x1 GIF of `docs/formatos/spf-fotos.md`.
fn doc_gif() -> Vec<u8> {
    vec![
        0x47, 0x49, 0x46, 0x38, 0x39, 0x61, 0x01, 0x00, 0x01, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00,
        0x00, 0xFF, 0xFF, 0xFF, 0x21, 0xF9, 0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x2C, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x02, 0x01, 0x44, 0x00, 0x3B,
    ]
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A PNG that only declares a huge size: a signature and an IHDR (no data).
fn png_declaring(width: u32, height: u32) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut header = Vec::new();
    header.extend_from_slice(b"IHDR");
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 6, 0, 0, 0]);
    out.extend_from_slice(&13u32.to_be_bytes());
    out.extend_from_slice(&header);
    out.extend_from_slice(&crc32(&header).to_be_bytes());
    out
}

/// A rig with the six-game base, the spelling file and these photo files
/// (`<name>` is the file stem) in the data directory, ready to open players.
struct Photos {
    tools: Tools,
}

impl Photos {
    fn new(files: &[(&str, &str, Vec<u8>)]) -> Photos {
        let mut tools = Tools::new();
        let photos = tools.dir.path().join("data").join("photos");
        std::fs::create_dir_all(&photos).expect("photos dir");
        for (stem, ext, bytes) in files {
            std::fs::write(photos.join(format!("{stem}.{ext}")), bytes).expect("photo");
        }
        tools.open_base(&six());
        tools.load_ssp();
        Photos { tools }
    }

    fn open(&mut self, name: &str) {
        self.tools.rig.app_msg(PlayerInfoMessage::Open {
            name: name.to_owned(),
        });
    }

    fn bytes(&self) -> Option<Arc<[u8]>> {
        self.tools
            .app()
            .player_info_view()
            .and_then(|v| v.photo)
            .map(|p| p.bytes)
    }

    /// The decoded picture on show (`None` while decoding, on failure and
    /// when the player has no photo).
    fn decoded(&self) -> Option<iced::widget::image::Handle> {
        let bytes = self.bytes()?;
        self.tools.shell().ui.photos.get(&bytes).cloned()
    }

    fn known(&self) -> bool {
        self.bytes()
            .is_some_and(|b| self.tools.shell().ui.photos.knows(&b))
    }

    /// Opens the player and answers its job, but stops at the first update
    /// that leaves a decoding task pending: returns that task unrun.
    fn open_until_decoding(&mut self, name: &str) -> Task<Message> {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let mut queue = vec![
            self.tools.rig.rig.shell.update(Message::App(
                PlayerInfoMessage::Open {
                    name: name.to_owned(),
                }
                .into(),
            )),
        ];
        for _ in 0..50 {
            let Some(task) = queue.pop() else {
                break;
            };
            let Some(stream) = into_stream(task) else {
                continue;
            };
            let outputs: Vec<Message> = rt.block_on(async {
                let mut stream = Box::pin(stream);
                let mut out = Vec::new();
                while let Some(action) = stream.next().await {
                    if let Action::Output(message) = action {
                        out.push(message);
                    }
                }
                out
            });
            for message in outputs {
                let next = self.tools.rig.rig.shell.update(message);
                if self.known() && self.decoded().is_none() {
                    return next;
                }
                queue.push(next);
            }
        }
        panic!("no decoding task was ever pending");
    }

    /// Tasks started by an update that changes nothing.
    fn idle_units(&mut self) -> usize {
        self.tools
            .rig
            .rig
            .shell
            .update(Message::Ui(UiMessage::ShowAbout(false)))
            .units()
    }
}

fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * k)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

impl Photos {
    /// The photos come from one `.spf` file (bytes kept in memory by the
    /// library, unlike loose files, which are read at every opening).
    fn new_spf(entries: &[(&str, Vec<u8>)]) -> Photos {
        let mut text = String::from("# test photos\n");
        for (name, bytes) in entries {
            text.push_str(&format!("photo \"{name}\" {{{}}}\n", base64(bytes)));
        }
        Photos::new(&[("set", "spf", text.into_bytes())])
    }
}

// ---------------------------------------------------------------- the cache

#[test]
fn a_player_with_a_photo_gets_it_decoded_in_the_cache() {
    let mut p = Photos::new(&[("Alfa, A", "png", png(3, 2))]);
    p.open("Alfa, A");
    assert!(p.bytes().is_some(), "the application hands over the bytes");
    assert!(p.decoded().is_some(), "the shell decoded them");
}

#[test]
fn gif_png_and_jpeg_photos_are_all_decoded() {
    let mut p = Photos::new(&[
        ("Alfa, A", "png", png(4, 4)),
        ("Beta, B", "jpg", jpeg(4, 4)),
        ("Gama, G", "gif", gif(4, 4)),
        ("Delta, D", "gif", doc_gif()),
    ]);
    for name in ["Alfa, A", "Beta, B", "Gama, G", "Delta, D"] {
        p.open(name);
        assert!(p.decoded().is_some(), "{name}");
    }
}

#[test]
fn a_player_without_a_photo_leaves_the_cache_untouched() {
    let mut p = Photos::new(&[("Alfa, A", "png", png(3, 2))]);
    p.open("Beta, B");
    assert!(p.bytes().is_none());
    assert!(p.decoded().is_none());
    assert_eq!(p.idle_units(), 0, "nothing to decode, no task");
}

#[test]
fn update_only_starts_the_decoding_and_the_task_answers_it() {
    let mut p = Photos::new(&[("Alfa, A", "png", png(3, 2))]);
    let task = p.open_until_decoding("Alfa, A");
    assert!(p.known(), "the cache knows the photo is being decoded");
    assert!(p.decoded().is_none(), "update did not decode");
    // View does not decode either.
    drop(p.tools.shell().view());
    assert!(p.decoded().is_none(), "view did not decode");
    p.tools.rig.drain(task);
    assert!(p.decoded().is_some(), "the task delivered the picture");
}

#[test]
fn going_back_to_a_loose_file_photo_answers_from_the_cache_without_decoding_again() {
    let mut p = Photos::new(&[("Alfa, A", "png", png(3, 2)), ("Gama, G", "png", png(2, 3))]);
    back_and_forth(&mut p);
}

#[test]
fn going_back_to_an_spf_photo_answers_from_the_cache_without_decoding_again() {
    let mut p = Photos::new_spf(&[("Alfa, A", png(3, 2)), ("Gama, G", png(2, 3))]);
    back_and_forth(&mut p);
}

fn back_and_forth(p: &mut Photos) {
    p.open("Alfa, A");
    let first = p.decoded().expect("alfa").id();
    p.open("Gama, G");
    let other = p.decoded().expect("gama").id();
    assert_ne!(first, other, "another player shows another picture");
    p.open("Alfa, A");
    assert_eq!(
        p.decoded().expect("alfa again").id(),
        first,
        "the cached handle came back (no new decoding)"
    );
    assert_eq!(p.idle_units(), 0, "and no task is started");
}

/// More players than the cache holds (its capacity is `CAPACITY` in
/// `src/photo.rs`, 32 since M9-9d/D4800: what a tournament table asks for at
/// once). The test only assumes it is smaller than this.
const MORE_THAN_THE_CACHE: usize = 40;

#[test]
fn the_cache_keeps_the_recent_spf_photos_and_drops_the_oldest() {
    let names: Vec<String> = (0..MORE_THAN_THE_CACHE)
        .map(|n| format!("P{n:02}, P"))
        .collect();
    let files: Vec<(&str, Vec<u8>)> = names
        .iter()
        .enumerate()
        .map(|(n, name)| (name.as_str(), png(2 + n as u32, 2)))
        .collect();
    let mut p = Photos::new_spf(&files);
    let p = &mut p;
    let mut ids = Vec::new();
    for name in &names {
        p.open(name);
        ids.push(p.decoded().expect(name).id());
    }
    // A few players back: still cached, no new decoding.
    let last = names.len() - 1;
    p.open(&names[last - 2]);
    assert_eq!(
        p.decoded().expect("recent").id(),
        ids[last - 2],
        "a recent photo is still cached"
    );
    assert_eq!(p.idle_units(), 0, "and no task is started");
    // The first one left: decoded again.
    p.open(&names[0]);
    let again = p.decoded().expect("the first, decoded again").id();
    assert_ne!(again, ids[0], "evicted entries are decoded anew");
}

// ------------------------------------------------------------ hostile input

fn assert_blank_and_quiet(p: &mut Photos, name: &str) {
    p.open(name);
    assert!(p.bytes().is_some(), "{name}: the application has bytes");
    assert!(p.known(), "{name}: the failure is remembered");
    assert!(p.decoded().is_none(), "{name}: nothing to draw");
    assert!(
        p.tools.app().notice.is_none(),
        "{name}: no notice in the interface: {:?}",
        p.tools.app().notice
    );
    // And it is not tried again on later updates.
    assert_eq!(p.idle_units(), 0, "{name}: no retry");
    assert_eq!(p.idle_units(), 0, "{name}: no retry, twice");
    // The window still draws.
    drop(p.tools.shell().view());
}

#[test]
fn corrupt_photos_leave_the_space_empty_without_notice_or_retry() {
    let mut truncated = png(8, 8);
    truncated.truncate(truncated.len() / 2);
    let mut gif_junk = b"GIF89a".to_vec();
    gif_junk.extend_from_slice(&[0xFF; 40]);
    let mut jpeg_junk = vec![0xFF, 0xD8, 0xFF, 0xE0];
    jpeg_junk.extend_from_slice(&[0x00; 30]);
    let mut p = Photos::new(&[
        ("Alfa, A", "png", truncated),
        ("Beta, B", "gif", gif_junk),
        ("Gama, G", "jpg", jpeg_junk),
    ]);
    for name in ["Alfa, A", "Beta, B", "Gama, G"] {
        assert_blank_and_quiet(&mut p, name);
    }
}

#[test]
fn a_photo_declaring_more_than_the_side_limit_is_blank() {
    let mut p = Photos::new(&[
        ("Alfa, A", "png", png_declaring(60_000, 60_000)),
        ("Beta, B", "png", png_declaring(4097, 1)),
    ]);
    assert_blank_and_quiet(&mut p, "Alfa, A");
    assert_blank_and_quiet(&mut p, "Beta, B");
}

#[test]
fn a_photo_at_the_side_limit_with_small_memory_is_decoded() {
    let mut p = Photos::new(&[("Alfa, A", "png", png(4096, 1))]);
    p.open("Alfa, A");
    assert!(p.decoded().is_some());
}

#[test]
fn a_declared_gif_that_is_really_a_png_follows_the_content() {
    // D4779: the decoder decides by what it reads.
    let mut p = Photos::new(&[("Alfa, A", "gif", png(3, 3))]);
    p.open("Alfa, A");
    // The core may reject the mismatch (extension x signature) or pass it on;
    // when it passes it on the content wins.
    if p.bytes().is_some() {
        assert!(p.decoded().is_some());
    }
}

#[test]
fn a_failed_photo_does_not_stop_the_next_player_from_showing_theirs() {
    let mut p = Photos::new(&[
        ("Alfa, A", "png", png(8, 8)[..20].to_vec()),
        ("Beta, B", "png", png(3, 3)),
    ]);
    p.open("Alfa, A");
    assert!(p.decoded().is_none());
    p.open("Beta, B");
    assert!(p.decoded().is_some());
}

// ----------------------------------------------------------------- drawing

fn red_bounds(shot: &Shot, height: u32) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    let mut any = false;
    for y in 0..height {
        for x in 0..shot.width {
            if shot.pixel(x, y) == RED_PIXEL {
                any = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    any.then_some((x0, y0, x1, y1))
}

const WINDOW: Size = Size::new(900.0, 800.0);

fn window_height() -> u32 {
    (WINDOW.height * SCALE) as u32
}

fn draw(p: &Photos) -> Shot {
    render(p.tools.shell().view(), WINDOW)
}

/// The width and height of the red area, in logical pixels.
fn red_size(shot: &Shot) -> Option<(f32, f32)> {
    red_bounds(shot, window_height())
        .map(|(x0, y0, x1, y1)| ((x1 - x0 + 1) as f32 / SCALE, (y1 - y0 + 1) as f32 / SCALE))
}

fn near(value: f32, expected: f32) -> bool {
    (value - expected).abs() <= 3.0
}

#[test]
fn the_photo_is_drawn_inside_a_160_by_200_box_with_its_proportions() {
    let _guard = render_lock();
    // Wide 2:1, tall 1:2 and square pictures, all smaller and larger than
    // the box, must fit it (Contain) without distortion.
    let cases = [
        (png(40, 20), 160.0, 80.0),
        (png(20, 40), 100.0, 200.0),
        (png(1, 1), 160.0, 160.0),
        (png(1600, 800), 160.0, 80.0),
    ];
    for (n, (bytes, width, height)) in cases.into_iter().enumerate() {
        let mut p = Photos::new(&[("Alfa, A", "png", bytes)]);
        p.open("Alfa, A");
        let (w, h) = red_size(&draw(&p)).unwrap_or_else(|| panic!("case {n}: no photo drawn"));
        assert!(
            near(w, width) && near(h, height),
            "case {n}: drawn {w}x{h}, expected {width}x{height}"
        );
    }
}

#[test]
fn a_player_without_a_photo_draws_no_picture() {
    let _guard = render_lock();
    let mut p = Photos::new(&[("Alfa, A", "png", png(4, 4))]);
    p.open("Beta, B");
    assert!(
        red_size(&draw(&p)).is_none(),
        "no red pixel without a photo"
    );
}

#[test]
fn the_photo_is_not_drawn_before_the_decoding_answers() {
    let _guard = render_lock();
    let mut p = Photos::new(&[("Alfa, A", "png", png(4, 4))]);
    let task = p.open_until_decoding("Alfa, A");
    assert!(red_size(&draw(&p)).is_none(), "empty while decoding");
    p.tools.rig.drain(task);
    assert!(red_size(&draw(&p)).is_some(), "drawn after the answer");
}

#[test]
fn switching_player_swaps_the_drawn_photo() {
    let _guard = render_lock();
    let mut p = Photos::new(&[
        ("Alfa, A", "png", png(40, 20)),
        ("Gama, G", "png", png(20, 40)),
    ]);
    p.open("Alfa, A");
    let (w1, h1) = red_size(&draw(&p)).expect("alfa");
    p.open("Gama, G");
    let (w2, h2) = red_size(&draw(&p)).expect("gama");
    assert!(w1 > h1 && h2 > w2, "wide then tall: {w1}x{h1}, {w2}x{h2}");
    p.open("Beta, B");
    assert!(red_size(&draw(&p)).is_none(), "no photo, no picture");
}

#[test]
fn a_huge_photo_does_not_stretch_the_card() {
    let _guard = render_lock();
    let card = |bytes: Vec<u8>| -> (f32, f32) {
        let mut p = Photos::new(&[("Alfa, A", "png", bytes)]);
        p.open("Alfa, A");
        let mut sim = p.tools.sim(WINDOW);
        let found = sim
            .find(|c: Candidate<'_>| match c {
                Candidate::Container {
                    id: Some(id),
                    bounds,
                    ..
                } if *id == iced::widget::Id::new("player-info-box") => Some(bounds),
                _ => None,
            })
            .expect("the card");
        (found.width, found.height)
    };
    let (w_small, h_small) = card(png(2, 2));
    let (w_huge, h_huge) = card(png(2400, 1200));
    assert!(
        (w_small - w_huge).abs() < 0.5 && (h_small - h_huge).abs() < 0.5,
        "{w_small}x{h_small} with a tiny photo, {w_huge}x{h_huge} with a big one"
    );
}

#[test]
fn photo_files_come_from_a_data_directory_of_the_test() {
    // Guards the fixture itself: nothing outside the temporary directory.
    let p = Photos::new(&[("Alfa, A", "png", png(1, 1))]);
    assert!(
        Path::new(&p.tools.dir.path().join("data").join("photos")).is_dir(),
        "photos live in the temporary data directory"
    );
}

#[test]
fn the_cache_keeps_the_recent_loose_file_photos() {
    let names = ["Alfa, A", "Beta, B", "Gama, G", "Delta, D", "Epsilon, E"];
    let files: Vec<(&str, &str, Vec<u8>)> = names
        .iter()
        .enumerate()
        .map(|(n, name)| (*name, "png", png(2 + n as u32, 2)))
        .collect();
    let mut p = Photos::new(&files);
    let mut ids = Vec::new();
    for name in names {
        p.open(name);
        ids.push(p.decoded().expect(name).id());
    }
    p.open("Beta, B");
    assert_eq!(
        p.decoded().expect("beta").id(),
        ids[1],
        "a recent photo is still cached"
    );
}

#[test]
fn spf_photos_are_decoded() {
    let mut p = Photos::new_spf(&[("Alfa, A", doc_gif()), ("Beta, B", png(2, 2))]);
    p.open("Alfa, A");
    assert!(p.decoded().is_some());
    p.open("Beta, B");
    assert!(p.decoded().is_some());
}
