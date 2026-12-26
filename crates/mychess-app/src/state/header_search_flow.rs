//! The header search window (spec M3-10, slice b): the form, the start of a
//! search, its answer, the first game of the filter and the saved searches.
//!
//! Everything here is bookkeeping, which `update` may do. The scan of the
//! database is the effect [`Effect::HeaderSearch`], run by `perform` on a
//! blocking thread over a copy of the filter of the slot (D4720).

use mychess_core::PartialDate;
use mychess_db::{AdvancedQuery, FILTER_LAST_MOVE, SavedSearch, TitleSet};

use super::AppState;
use crate::advanced_search::{AdvancedKind, AdvancedSearchMessage, SearchOp};
use crate::bases::OpenControl;
use crate::effect::Effect;
use crate::error::RequestId;
use crate::flow::AppNotice;
use crate::game_info::MAX_NAME_MATCHES;
use crate::header_search::{
    GameNumberPreset, HeaderDone, HeaderFailure, HeaderField, HeaderSavedCommand,
    HeaderSavedFailure, HeaderSavedOutcome, HeaderSearchMessage, HeaderSearchNotice,
    HeaderSearchUi, HeaderSearchView, HeaderSide, HeaderSummary, Running, SAVED_QUEUE_MAX,
    SavedPending, eco_presets,
};
use crate::tree::TreeMessage;

impl AppState {
    /// The state of the header search window.
    pub fn header_search(&self) -> &HeaderSearchUi {
        &self.header_search
    }

    /// What the window draws, if it is open (D4734).
    pub fn header_search_view(&self) -> Option<HeaderSearchView> {
        if !self.header_search.open {
            return None;
        }
        Some(self.header_search.build_view(
            self.prefs.advanced_search.header_op,
            &self.bases,
            self.spelling.is_loaded(),
            self.advanced_saved_dir(),
        ))
    }

    /// Whether a header search is running.
    pub(crate) fn header_search_running(&self) -> bool {
        self.header_search.running.is_some()
    }

    /// Stops the search in flight (the program is ending).
    pub(crate) fn header_search_cancel(&self) {
        self.header_search.cancel();
    }

    fn header_notice(&mut self, notice: HeaderSearchNotice) {
        self.header_search.issue = Some(notice.clone());
        self.notice = Some(AppNotice::HeaderSearch(notice));
    }

    /// Closes the window and stops a search nobody watches any more (D4719);
    /// its answer is dropped by the request.
    fn header_close(&mut self) {
        self.header_search.open = false;
        self.header_search.suggestions = None;
        if let Some(old) = self.header_search.running.take() {
            old.control.cancel();
            self.header_notice(HeaderSearchNotice::Interrupted);
        }
    }

    /// The answer of the clock to "Year to today" (D4705). `true` if the
    /// request was this window's.
    pub(crate) fn header_today(&mut self, request: RequestId, date: PartialDate) -> bool {
        if self.header_search.pending_today != Some(request) {
            return false;
        }
        self.header_search.pending_today = None;
        let (Some(year), Some(month), Some(day)) = (date.year(), date.month(), date.day()) else {
            return true;
        };
        // 29 February has no counterpart a year earlier.
        let (last_month, last_day) = if month == 2 && day == 29 {
            (2, 28)
        } else {
            (month, day)
        };
        // Year 1 has no year before it, and `PartialDate` reads year zero as
        // unknown, so the minimum would become `????.mm.dd`: a bound on the day
        // but not on the year, which is not what the button promises. Such a
        // date leaves both fields as they were. The same goes for a date no
        // `PartialDate` can hold.
        let Some(last_year) = year.checked_sub(1).filter(|y| *y != 0) else {
            return true;
        };
        let Ok(from) = PartialDate::new(Some(last_year), Some(last_month), Some(last_day)) else {
            return true;
        };
        let from = from.to_string();
        let ui = &mut self.header_search;
        ui.form.set_text(HeaderField::DateMin, from);
        ui.form.set_text(HeaderField::DateMax, date.to_string());
        ui.revalidate();
        true
    }

    /// Handles a [`HeaderSearchMessage`].
    #[allow(clippy::too_many_lines)] // one flat match over the messages reads best
    pub(crate) fn header_search_message(
        &mut self,
        message: HeaderSearchMessage,
        effects: &mut Vec<Effect>,
    ) {
        match message {
            // Opening an open window changes nothing (D4701).
            HeaderSearchMessage::Open => {
                if !self.header_search.open {
                    self.header_search.open = true;
                    self.header_search.issue = None;
                    self.header_search.revalidate();
                }
            }
            HeaderSearchMessage::Close => self.header_close(),
            HeaderSearchMessage::SetText(field, text) => {
                let suggestions = field
                    .name_kind()
                    .map(|kind| self.names.matches(kind, &text, MAX_NAME_MATCHES))
                    .filter(|found| !found.is_empty())
                    .map(|found| (field, found));
                let ui = &mut self.header_search;
                ui.form.set_text(field, text);
                ui.suggestions = suggestions;
                ui.revalidate();
            }
            HeaderSearchMessage::AcceptSuggestion(field, name) => {
                let ui = &mut self.header_search;
                ui.form.set_text(field, name);
                ui.suggestions = None;
                ui.revalidate();
            }
            HeaderSearchMessage::SetIgnoreColors(on) => {
                self.header_search.form.ignore_colors = on;
            }
            HeaderSearchMessage::SetTitle { white, title, on } => {
                let form = &mut self.header_search.form;
                let set = if white {
                    &mut form.white_titles
                } else {
                    &mut form.black_titles
                };
                set.set(title.bit(), on);
            }
            HeaderSearchMessage::SetResult(result, on) => {
                use crate::header_search::HeaderResult;
                let results = &mut self.header_search.form.results;
                match result {
                    HeaderResult::WhiteWins => results.white = on,
                    HeaderResult::Draw => results.draw = on,
                    HeaderResult::BlackWins => results.black = on,
                    HeaderResult::Unknown => results.none = on,
                }
            }
            HeaderSearchMessage::SetIncludeNoEco(on) => {
                self.header_search.form.include_no_eco = on;
            }
            HeaderSearchMessage::ApplyEcoPreset(index) => {
                if let Some(preset) = eco_presets().nth(index) {
                    let ui = &mut self.header_search;
                    ui.form.set_text(HeaderField::EcoMin, preset.min.to_owned());
                    ui.form.set_text(HeaderField::EcoMax, preset.max.to_owned());
                    ui.revalidate();
                }
            }
            HeaderSearchMessage::SetEndSide(side, on) => {
                let form = &mut self.header_search.form;
                match side {
                    HeaderSide::White => form.end_white = on,
                    HeaderSide::Black => form.end_black = on,
                }
            }
            HeaderSearchMessage::SetGameEnd(end) => self.header_search.form.game_end = end,
            HeaderSearchMessage::SetGameNumbers(preset) => {
                let (min, max) = match preset {
                    GameNumberPreset::All => ("1".to_owned(), "-1".to_owned()),
                    GameNumberPreset::First(n) => ("1".to_owned(), n.to_string()),
                    GameNumberPreset::Last(n) => (format!("-{n}"), "-1".to_owned()),
                };
                let ui = &mut self.header_search;
                ui.form.set_text(HeaderField::GameNumberMin, min);
                ui.form.set_text(HeaderField::GameNumberMax, max);
                ui.revalidate();
            }
            HeaderSearchMessage::SetPreComment(on) => self.header_search.form.pre_comment = on,
            HeaderSearchMessage::SetPostComment(on) => self.header_search.form.post_comment = on,
            HeaderSearchMessage::SetIgnoreCase(on) => self.header_search.form.ignore_case = on,
            HeaderSearchMessage::SetFlag(flag, choice) => {
                self.header_search.set_flag(flag, choice);
            }
            HeaderSearchMessage::SetAllFlags(choice) => {
                for flag in crate::header_search::HeaderFlag::ALL {
                    if flag.in_batch() {
                        self.header_search.set_flag(flag, choice);
                    }
                }
            }
            HeaderSearchMessage::ToggleFlags => {
                self.header_search.flags_open = !self.header_search.flags_open;
            }
            HeaderSearchMessage::SetOp(op) => {
                self.advanced_prefs(|p| p.header_op = op, effects);
            }
            HeaderSearchMessage::Defaults => {
                // Not the operation (a preference) and not the section of
                // flags (D4717).
                let ui = &mut self.header_search;
                ui.form = HeaderSearchUi::default().form;
                ui.suggestions = None;
                ui.issue = None;
                ui.revalidate();
            }
            HeaderSearchMessage::YearToToday => {
                let request = self.new_request();
                self.header_search.pending_today = Some(request);
                effects.push(Effect::QueryToday { request });
            }
            HeaderSearchMessage::Start => self.header_start(effects),
            HeaderSearchMessage::Stop => self.header_search.cancel(),
            HeaderSearchMessage::Progress => {
                if let Some(running) = &self.header_search.running {
                    self.header_search.progress = running.control.progress();
                }
            }
            HeaderSearchMessage::Finished { request, result } => {
                self.header_finished(request, result, effects);
            }
            HeaderSearchMessage::Cancelled { request } => {
                if self.header_search.running.as_ref().map(|r| r.request) == Some(request) {
                    self.header_search.running = None;
                    self.header_notice(HeaderSearchNotice::Interrupted);
                }
            }
            HeaderSearchMessage::Save(name) => self.header_save(&name, effects),
            HeaderSearchMessage::OpenFile(path) => {
                self.header_saved_command(None, HeaderSavedCommand::OpenFile(path), effects);
            }
            HeaderSearchMessage::SavedDone { request, result } => {
                self.header_saved_done(request, result, effects);
            }
        }
    }

    // ---- running ----

    /// The query of the form with the operation of the preferences, or the
    /// notice that refuses it (the fields in error are marked).
    fn header_query(&mut self) -> Result<mychess_db::HeaderSearch, HeaderSearchNotice> {
        match self.header_search.form.query() {
            Ok(mut query) => {
                query.op = self.prefs.advanced_search.header_op.engine();
                Ok(query)
            }
            Err(errors) => {
                self.header_search.errors = errors;
                Err(HeaderSearchNotice::InvalidForm)
            }
        }
    }

    fn header_start(&mut self, effects: &mut Vec<Effect>) {
        // The button is disabled while a search runs (D4703).
        if self.header_search.running.is_some() || self.list_busy() {
            return;
        }
        let mut query = match self.header_query() {
            Ok(query) => query,
            Err(notice) => return self.header_notice(notice),
        };
        // Without a spelling file the titles are unknown: the toggles are
        // disabled and every title is accepted (D4709).
        if !self.spelling.is_loaded() {
            query.white_titles = TitleSet::all();
            query.black_titles = TitleSet::all();
        }
        let id = self.bases.current();
        let Some(slot) = self.bases.slot(id).filter(|s| !s.needs_reload) else {
            return self.header_notice(HeaderSearchNotice::NoDatabase);
        };
        if slot.total() == 0 {
            return self.header_notice(HeaderSearchNotice::EmptyDatabase);
        }
        let (source, filter) = (slot.source.clone(), Box::new(slot.filter.clone()));
        let (len, count) = (slot.total(), slot.filtered());
        let request = self.new_request();
        let control = OpenControl::new();
        self.header_search.running = Some(Running {
            request,
            slot: id,
            source: source.clone(),
            len,
            count,
            control: control.clone(),
        });
        self.header_search.progress = (0, 0);
        self.header_search.issue = None;
        effects.push(Effect::HeaderSearch {
            request,
            slot: id,
            source,
            filter,
            query: Box::new(query),
            stats: self.player_stats(id),
            spelling: self.spelling.spelling().cloned(),
            control,
        });
    }

    fn header_finished(
        &mut self,
        request: RequestId,
        result: Result<Box<HeaderDone>, HeaderFailure>,
        effects: &mut Vec<Effect>,
    ) {
        if self.header_search.running.as_ref().map(|r| r.request) != Some(request) {
            return;
        }
        let Some(running) = self.header_search.running.take() else {
            return;
        };
        let done = match result {
            Ok(done) => *done,
            Err(HeaderFailure::Search(mychess_db::SearchError::FilterSize { .. })) => {
                return self.header_notice(HeaderSearchNotice::Stale);
            }
            Err(_) => return self.header_notice(HeaderSearchNotice::Failed),
        };
        if done.report.interrupted {
            return self.header_notice(HeaderSearchNotice::Interrupted);
        }
        // The slot must still hold the database and the filter the search
        // began with, or the answer describes something else (D4720).
        let current = self.bases.slot(running.slot).is_some_and(|slot| {
            slot.source == running.source
                && !slot.needs_reload
                && slot.total() == running.len
                && slot.filtered() == running.count
        });
        if !current || done.filter.len() != running.len {
            return self.header_notice(HeaderSearchNotice::Stale);
        }
        let report = done.report;
        let Some(slot) = self.bases.slot_mut(running.slot) else {
            return;
        };
        slot.filter = done.filter;
        slot.filter_changed();
        slot.list.first = 1;
        // The value 255 stands for "last move" (`help.tcl` "mainline").
        let first = slot.filter.first().map(|n| {
            let ply = if slot.filter.get(n) == FILTER_LAST_MOVE {
                usize::MAX
            } else {
                usize::from(slot.filter.ply(n))
            };
            (n, ply)
        });
        self.header_search.summary = Some(HeaderSummary {
            slot: running.slot,
            matched: report.matched,
            start_count: report.start_count,
            elapsed: report.elapsed,
            unreadable: report.unreadable_total,
        });
        self.header_search.issue = None;
        if report.unreadable_total > 0 {
            self.header_notice(HeaderSearchNotice::Unreadable {
                count: report.unreadable_total,
            });
        }
        // The first game of the filter (D4718); with an empty filter the
        // current game stays and the line of the window says "empty".
        if let Some((number, ply)) = first {
            self.advanced_load_first(running.slot, number, ply, effects);
        }
        self.tree_message(TreeMessage::SetAdjust(false), effects);
    }

    // ---- saved searches ----

    fn header_save(&mut self, name: &str, effects: &mut Vec<Effect>) {
        let query = match self.header_query() {
            Ok(query) => query,
            Err(notice) => return self.header_notice(notice),
        };
        let Ok(saved) = SavedSearch::new(name, query) else {
            return self.header_notice(HeaderSearchNotice::InvalidSavedName);
        };
        let Some(dir) = self.advanced_saved_dir() else {
            return self.header_notice(HeaderSearchNotice::NoSavedFolder);
        };
        self.header_saved_command(
            Some(dir),
            HeaderSavedCommand::Save(Box::new(saved)),
            effects,
        );
    }

    /// Asks for a saved-search operation: one at a time, the others wait
    /// their turn (D4725).
    fn header_saved_command(
        &mut self,
        dir: Option<std::path::PathBuf>,
        command: HeaderSavedCommand,
        effects: &mut Vec<Effect>,
    ) {
        if self.header_search.saved_op.is_some() {
            if self.header_search.saved_queue.len() >= SAVED_QUEUE_MAX {
                return self.header_notice(HeaderSearchNotice::SavedFailed);
            }
            self.header_search.saved_queue.push_back((dir, command));
            return;
        }
        self.header_saved_issue(dir, command, effects);
    }

    fn header_saved_issue(
        &mut self,
        dir: Option<std::path::PathBuf>,
        command: HeaderSavedCommand,
        effects: &mut Vec<Effect>,
    ) {
        let request = self.new_request();
        self.header_search.saved_op = Some(SavedPending {
            request,
            open: matches!(command, HeaderSavedCommand::OpenFile(_)),
        });
        effects.push(Effect::HeaderSavedSearch {
            request,
            dir,
            command,
        });
    }

    fn header_saved_done(
        &mut self,
        request: RequestId,
        result: Result<HeaderSavedOutcome, HeaderSavedFailure>,
        effects: &mut Vec<Effect>,
    ) {
        if self.header_search.saved_op.as_ref().map(|op| op.request) != Some(request) {
            return;
        }
        let Some(op) = self.header_search.saved_op.take() else {
            return;
        };
        self.header_saved_outcome(op.open, result, effects);
        // The next operation waiting goes now.
        if self.header_search.saved_op.is_none()
            && let Some((dir, command)) = self.header_search.saved_queue.pop_front()
        {
            self.header_saved_issue(dir, command, effects);
        }
    }

    fn header_saved_outcome(
        &mut self,
        opened: bool,
        result: Result<HeaderSavedOutcome, HeaderSavedFailure>,
        effects: &mut Vec<Effect>,
    ) {
        let outcome = match result {
            Ok(outcome) => outcome,
            Err(HeaderSavedFailure::InvalidName) => {
                return self.header_notice(HeaderSearchNotice::InvalidSavedName);
            }
            Err(HeaderSavedFailure::UnsupportedType) => {
                // A kind that is not known changes nothing (D4724).
                return self.header_notice(HeaderSearchNotice::UnsupportedType);
            }
            Err(_) => {
                return self.header_notice(if opened {
                    HeaderSearchNotice::OpenFailed
                } else {
                    HeaderSearchNotice::SavedFailed
                });
            }
        };
        match outcome {
            HeaderSavedOutcome::Saved(name) => self.header_notice(HeaderSearchNotice::Saved(name)),
            HeaderSavedOutcome::Opened { search, warnings } => {
                let op = SearchOp::from_engine(search.op);
                self.header_search.apply_search(&search);
                self.advanced_prefs(|p| p.header_op = op, effects);
                self.header_notice(HeaderSearchNotice::Opened { warnings });
            }
            HeaderSavedOutcome::Material { search, warnings } => {
                // A material `.sso` belongs to the advanced searches: they
                // open filled in and this window goes away (D4724). The window
                // going away stops a running search, as closing it does.
                self.header_close();
                self.advanced_search_message(
                    AdvancedSearchMessage::Open(AdvancedKind::Material),
                    effects,
                );
                self.advanced_apply_query(AdvancedQuery::Material(*search), effects);
                self.advanced_notice(crate::advanced_search::AdvancedSearchNotice::Imported {
                    warnings,
                });
            }
        }
    }
}
