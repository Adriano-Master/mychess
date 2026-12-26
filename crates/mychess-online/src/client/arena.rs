//! Arena tournament calls of the [`Client`] (spec m8-13, D3904-D3908,
//! D3911, D3947).
//!
//! Reads (`info`, `list`, `results`) need no token; `info` uses the client's
//! token when it has one (it adds `me` and personal verdicts). Writes need
//! `tournament:write`: a 403 becomes [`Error::ScopeMissing`] naming it. None
//! of these calls is ever repeated automatically (D3947): a lost answer may
//! hide a success. Tournament ids are [`ArenaId`]s, so a hostile id cannot
//! reach a URL.

use reqwest::Method;

use super::Client;
use crate::{
    arena_setup::{ArenaSetup, JoinParams},
    error::{Error, Result},
    gate::Priority,
    models::{ArenaId, ArenaInfo, ArenaList, ArenaResult, ArenaResults},
    ndjson::{Line, LineFramer},
};

/// Largest `/results` body (spec D3933).
const MAX_RESULTS_BODY: usize = 2 << 20;
/// Most `nb` the client asks for.
const MAX_RESULTS: u32 = 200;
/// Most rows kept from a `/results` body.
const MAX_ROWS: usize = 500;

/// Names the scope in a 403 of a tournament write.
fn needs_tournament_scope(error: Error) -> Error {
    match error {
        Error::ScopeMissing { .. } => Error::ScopeMissing {
            scope: "tournament:write".to_owned(),
        },
        other => other,
    }
}

impl Client {
    /// `GET /api/tournament/{id}?page=N` (10 players per page, `page` 1-200).
    ///
    /// # Errors
    /// [`Error::InvalidArgument`] for a page outside 1-200;
    /// [`Error::NotFound`], [`Error::Protocol`] for an undecodable answer, and
    /// the usual request errors.
    pub async fn arena_info(&self, id: &ArenaId, page: u32) -> Result<ArenaInfo> {
        if !(1..=200).contains(&page) {
            return Err(Error::InvalidArgument { what: "page" });
        }
        let mut url = self.url(&["api", "tournament", id.as_str()])?;
        url.query_pairs_mut().append_pair("page", &page.to_string());
        let reply = self
            .call(self.request(Method::GET, url), Priority::Normal)
            .await?;
        ArenaInfo::from_json(&reply.body)
    }

    /// `GET /api/tournament`: the public lists, without the token.
    ///
    /// # Errors
    /// [`Error::Protocol`] for an undecodable answer and the usual request
    /// errors.
    pub async fn arena_list(&self) -> Result<ArenaList> {
        let rb = self
            .inner
            .http
            .request(Method::GET, self.url(&["api", "tournament"])?);
        let reply = self.call(rb, Priority::Normal).await?;
        ArenaList::from_json(&reply.body)
    }

    /// `POST /api/tournament/{id}/join` (also resumes a pause). The password
    /// or entry code travels only in the form body (D3911).
    ///
    /// # Errors
    /// A 400 is [`Error::Rejected`]; map its reason with
    /// [`JoinRefusal::from_error`](crate::models::JoinRefusal::from_error).
    /// 403 is [`Error::ScopeMissing`] for `tournament:write`; 429 is
    /// [`Error::RateLimited`].
    pub async fn arena_join(&self, id: &ArenaId, params: &JoinParams) -> Result<()> {
        let url = self.url(&["api", "tournament", id.as_str(), "join"])?;
        let mut fields = vec![(
            "pairMeAsap".to_owned(),
            if params.pair_me_asap { "true" } else { "false" }.to_owned(),
        )];
        if let Some(code) = &params.entry_code {
            fields.push(("password".to_owned(), code.expose().to_owned()));
        }
        let rb = self.request(Method::POST, url).form(&fields);
        self.call(rb, Priority::Normal)
            .await
            .map(|_| ())
            .map_err(needs_tournament_scope)
    }

    /// `POST /api/tournament/{id}/withdraw`: leaves before the start, pauses
    /// afterwards.
    ///
    /// # Errors
    /// The usual request errors (403 names `tournament:write`).
    pub async fn arena_withdraw(&self, id: &ArenaId) -> Result<()> {
        let url = self.url(&["api", "tournament", id.as_str(), "withdraw"])?;
        self.call(self.request(Method::POST, url), Priority::Normal)
            .await
            .map(|_| ())
            .map_err(needs_tournament_scope)
    }

    /// `GET /api/tournament/{id}/results?nb=N` (NDJSON, without the token).
    /// The body is limited to 2 MiB; a line that is not a result is skipped
    /// and counted; an unterminated last line that does not decode marks the
    /// answer incomplete (D3933).
    ///
    /// # Errors
    /// [`Error::InvalidArgument`] for `nb` outside 1-200;
    /// [`Error::LineTooLong`] for a body over the limit or a line over 1 MiB.
    pub async fn arena_results(&self, id: &ArenaId, nb: u32) -> Result<ArenaResults> {
        if !(1..=MAX_RESULTS).contains(&nb) {
            return Err(Error::InvalidArgument {
                what: "result count",
            });
        }
        let mut url = self.url(&["api", "tournament", id.as_str(), "results"])?;
        url.query_pairs_mut().append_pair("nb", &nb.to_string());
        let rb = self
            .inner
            .http
            .request(Method::GET, url)
            .header(reqwest::header::ACCEPT, "application/x-ndjson");
        let reply = self
            .call_limited(rb, Priority::Normal, MAX_RESULTS_BODY)
            .await?;
        let mut framer = LineFramer::new();
        let mut lines = framer.push(&reply.body)?;
        let unterminated = framer.finish_stream();
        let mut out = ArenaResults::default();
        let had_tail = unterminated.is_some();
        lines.extend(unterminated);
        let total = lines.len();
        for (i, line) in lines.into_iter().enumerate() {
            let Line::Text(text) = line else {
                if !matches!(line, Line::KeepAlive) {
                    out.skipped = out.skipped.saturating_add(1);
                }
                continue;
            };
            match ArenaResult::parse_line(&text) {
                Some(row) if out.rows.len() < MAX_ROWS => out.rows.push(row),
                Some(_) => {}
                None if had_tail && i + 1 == total => out.incomplete = true,
                None => out.skipped = out.skipped.saturating_add(1),
            }
        }
        Ok(out)
    }

    /// `POST /api/tournament`: creates a tournament (the server does not join
    /// the creator, D3946). Never repeated (D3947). The setup is **not**
    /// validated here: call [`ArenaSetup::validate`] first.
    ///
    /// # Errors
    /// [`Error::FormRejected`] for a 400 on a form field; [`Error::Protocol`]
    /// when the success answer cannot be read (the tournament may exist);
    /// 403 names `tournament:write`.
    pub async fn arena_create(&self, setup: &ArenaSetup) -> Result<ArenaInfo> {
        let url = self.url(&["api", "tournament"])?;
        let rb = self.request(Method::POST, url).form(&setup.form_fields());
        let reply = self
            .call_form(rb, Priority::Normal)
            .await
            .map_err(needs_tournament_scope)?;
        ArenaInfo::from_json(&reply.body)
    }

    /// `POST /api/tournament/{id}` with every field of the setup (spec 2.1:
    /// the path has no `/update`). A 303 (not the creator) is
    /// [`Error::Redirect`]. Never repeated.
    ///
    /// # Errors
    /// As [`Client::arena_create`], plus [`Error::Redirect`] and
    /// [`Error::NotFound`].
    pub async fn arena_update(&self, id: &ArenaId, setup: &ArenaSetup) -> Result<ArenaInfo> {
        self.update_with(id, setup.form_fields()).await
    }

    /// [`Client::arena_update`] sending the fields that
    /// [`ArenaSetup::form_fields_for`] allows for the tournament's current
    /// state.
    ///
    /// # Errors
    /// See [`Client::arena_update`].
    pub async fn arena_update_for(
        &self,
        id: &ArenaId,
        setup: &ArenaSetup,
        old: &ArenaInfo,
    ) -> Result<ArenaInfo> {
        self.update_with(id, setup.form_fields_for(old)).await
    }

    async fn update_with(&self, id: &ArenaId, fields: Vec<(String, String)>) -> Result<ArenaInfo> {
        let url = self.url(&["api", "tournament", id.as_str()])?;
        let rb = self.request(Method::POST, url).form(&fields);
        let reply = self
            .call_form(rb, Priority::Normal)
            .await
            .map_err(needs_tournament_scope)?;
        ArenaInfo::from_json(&reply.body)
    }

    /// `POST /api/tournament/{id}/terminate`. A 303 (not the creator) is
    /// [`Error::Redirect`]. Never repeated.
    ///
    /// # Errors
    /// The usual request errors (403 names `tournament:write`).
    pub async fn arena_terminate(&self, id: &ArenaId) -> Result<()> {
        let url = self.url(&["api", "tournament", id.as_str(), "terminate"])?;
        self.call(self.request(Method::POST, url), Priority::Normal)
            .await
            .map(|_| ())
            .map_err(needs_tournament_scope)
    }
}
