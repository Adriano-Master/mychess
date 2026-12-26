//! Shared helpers of the `m8_13_gui_*` tests (spec
//! `docs/specs/m8-13-lichess-torneios-arena.md`, section 10, slice c). No
//! test touches the network: the tournament is put in the state the replies
//! of the server would leave it in, and the effects of the application are
//! never run.
#![allow(
    dead_code,
    unused_imports,
    unreachable_pub,
    clippy::unwrap_used,
    clippy::expect_used
)]

use iced::Size;
use mychess_app::Message as AppMessage;
use mychess_app::online::{ArenaMessage, ArenaPhase, OnlineMessage};
use mychess_gui::Message;
use mychess_gui::windows::layout::PaneKind;
use mychess_online::models::ArenaInfo;

use super::common::Rig;

pub const SIZE: Size = Size::new(1400.0, 900.0);
pub const ARENA: &str = "AbCdEfGh";

pub const STARTED: &str = include_str!("../../../mychess-online/tests/fixtures/arena_started.json");
pub const PRIVATE: &str = include_str!("../../../mychess-online/tests/fixtures/arena_private.json");
pub const FINISHED: &str =
    include_str!("../../../mychess-online/tests/fixtures/arena_finished.json");

/// Follows the tournament described by `json` as the user `alice`, with the
/// panel open.
pub fn follow(rig: &mut Rig, json: &str, phase: ArenaPhase) {
    let mut info = ArenaInfo::from_json(json.as_bytes()).expect("a fixture");
    info.my_username = Some("alice".to_owned());
    let arena = &mut rig.shell.app.online.arena;
    arena.id = Some(info.id.clone());
    arena.info = Some(info);
    arena.phase = phase;
    rig.shell.ui.open_pane(PaneKind::Arena);
    rig.sync();
}

pub fn has(rig: &Rig, label: &str) -> bool {
    rig.sim(SIZE).find(label).is_ok()
}

pub fn click(rig: &Rig, label: &str) -> Vec<Message> {
    let mut sim = rig.sim(SIZE);
    sim.click(label)
        .unwrap_or_else(|e| panic!("no button {label:?}: {e:?}"));
    sim.into_messages().collect()
}

/// Clicks `label` when it exists; no messages otherwise.
pub fn click_opt(rig: &Rig, label: &str) -> Vec<Message> {
    let mut sim = rig.sim(SIZE);
    if sim.click(label).is_err() {
        return Vec::new();
    }
    sim.into_messages().collect()
}

/// Whether `message` is an Arena command of the application that `wanted`
/// accepts.
pub fn is_arena(message: &Message, wanted: impl Fn(&ArenaMessage) -> bool) -> bool {
    matches!(
        message,
        Message::App(AppMessage::Online(OnlineMessage::Arena(m))) if wanted(m)
    )
}
